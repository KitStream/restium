use std::collections::HashMap;

use petgraph::graph::DiGraph;
use petgraph::graph::NodeIndex;
use petgraph::visit::{EdgeRef, NodeIndexable};

use crate::config::ResourceSpec;
use crate::config::validation::{extract_references_from_value, extract_refs_from_string};

/// Directed acyclic graph of resource dependencies used for topological ordering.
#[derive(Debug)]
pub struct DependencyGraph {
    graph: DiGraph<String, ()>,
}

impl DependencyGraph {
    /// Build a dependency graph from resource specs.
    ///
    /// Edges are derived from both explicit `depends_on` declarations
    /// and implicit `${resource.output.field}` template references found
    /// in endpoint, payload, and read_endpoint fields.
    ///
    /// Returns an error if any dependency target does not exist.
    pub fn build(resources: &[ResourceSpec]) -> Result<Self, String> {
        let mut graph = DiGraph::new();
        let mut node_indices = HashMap::new();

        for r in resources {
            let idx = graph.add_node(r.name.clone());
            node_indices.insert(r.name.clone(), idx);
        }

        for r in resources {
            let from = node_indices[&r.name];

            // Explicit depends_on
            if let Some(ref deps) = r.depends_on {
                for dep in deps {
                    let to = *node_indices.get(dep.as_str()).ok_or_else(|| {
                        format!("Resource '{}' depends on unknown resource '{dep}'", r.name)
                    })?;
                    // Edge direction: dependency -> dependent (dep is processed before r)
                    graph.update_edge(to, from, ());
                }
            }

            // Implicit dependencies from template references
            let mut refs: Vec<(String, String)> = Vec::new();
            extract_refs_from_string(&r.endpoint, &mut refs);
            if let Some(ref payload) = r.payload {
                extract_references_from_value(payload, &mut refs);
            }
            if let Some(ref read_ep) = r.read_endpoint {
                extract_refs_from_string(read_ep, &mut refs);
            }

            for (ref_name, _) in &refs {
                if let Some(&to) = node_indices.get(ref_name.as_str()) {
                    // Edge direction: referenced resource -> this resource
                    graph.update_edge(to, from, ());
                }
                // Unknown references are NOT an error here — validation.rs handles that
            }
        }

        Ok(Self { graph })
    }

    /// Return resource names in topological order (dependencies first).
    ///
    /// Returns an error with the cycle path if the graph contains a cycle.
    pub fn topological_sort(&self) -> Result<Vec<String>, String> {
        match petgraph::algo::toposort(&self.graph, None) {
            Ok(indices) => Ok(indices.iter().map(|i| self.graph[*i].clone()).collect()),
            Err(cycle) => {
                let cycle_path = self.find_cycle_path(cycle.node_id());
                Err(format!("Circular dependency detected: {cycle_path}"))
            }
        }
    }

    /// Walk the graph from `start` to reconstruct a human-readable cycle path.
    fn find_cycle_path(&self, start: NodeIndex) -> String {
        let mut visited = vec![false; self.graph.node_bound()];
        let mut stack = vec![false; self.graph.node_bound()];
        let mut path = Vec::new();

        if let Some(cycle) = self.dfs_cycle(start, &mut visited, &mut stack, &mut path) {
            return cycle;
        }

        // Fallback: just name the node involved
        self.graph[start].clone()
    }

    fn dfs_cycle(
        &self,
        node: NodeIndex,
        visited: &mut [bool],
        stack: &mut [bool],
        path: &mut Vec<NodeIndex>,
    ) -> Option<String> {
        let idx = self.graph.to_index(node);
        visited[idx] = true;
        stack[idx] = true;
        path.push(node);

        let mut neighbors: Vec<NodeIndex> = self.graph.edges(node).map(|e| e.target()).collect();
        neighbors.sort_by_key(|n| &self.graph[*n]);

        for neighbor in neighbors {
            let nidx = self.graph.to_index(neighbor);
            if stack[nidx] {
                // Found cycle — extract path from where the cycle starts
                if let Some(pos) = path.iter().position(|&n| n == neighbor) {
                    let cycle_names: Vec<&str> = path[pos..]
                        .iter()
                        .map(|&n| self.graph[n].as_str())
                        .collect();
                    let start_name = self.graph[neighbor].as_str();
                    return Some(format!("{} -> {start_name}", cycle_names.join(" -> ")));
                }
            }
            if !visited[nidx]
                && let Some(cycle) = self.dfs_cycle(neighbor, visited, stack, path)
            {
                return Some(cycle);
            }
        }

        path.pop();
        stack[idx] = false;
        None
    }
}
