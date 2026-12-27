//! Minimum-cost flow in a directed graph.

use crate::internal_type_traits::Integral;

/// An edge of a [`MinCostFlowGraph`] and its current flow.
#[derive(Clone, Debug)]
pub struct MinCostFlowEdge<T> {
    /// The vertex the edge starts at.
    pub from: usize,
    /// The vertex the edge ends at.
    pub to: usize,
    /// The original capacity.
    pub cap: T,
    /// The amount of flow sent along the edge.
    pub flow: T,
    /// The cost per unit of flow.
    pub cost: T,
}

/// A directed graph with capacities and nonnegative costs on its edges.
///
/// Add all edges before calling either [`flow`](Self::flow) or
/// [`slope`](Self::slope). Call only one of them, once per graph.
/// Both update the flows returned by [`get_edge`](Self::get_edge) and
/// [`edges`](Self::edges).
///
/// Use a signed integer type `T` large enough for the capacities, flow,
/// total cost and intermediate costs. The maximum value of `T` is reserved
/// for unreachable distances.
///
/// # Example
///
/// ```
/// use ac_library::MinCostFlowGraph;
///
/// let mut graph = MinCostFlowGraph::<i64>::new(3);
/// graph.add_edge(0, 1, 2, 1);
/// graph.add_edge(1, 2, 2, 2);
/// let direct = graph.add_edge(0, 2, 3, 5);
///
/// // Two units go via vertex 1 at a cost of 3 each. One goes directly.
/// assert_eq!(graph.flow(0, 2, 3), (3, 11));
/// assert_eq!(graph.get_edge(direct).flow, 1);
/// ```
#[derive(Clone, Debug)]
pub struct MinCostFlowGraph<T> {
    pos: Vec<(usize, usize)>,
    g: Vec<Vec<_Edge<T>>>,
}

impl<T> MinCostFlowGraph<T>
where
    T: Integral + std::ops::Neg<Output = T>,
{
    /// Creates a graph with vertices `0..n` and no edges.
    ///
    /// # Complexity
    ///
    /// - $O(n)$
    pub fn new(n: usize) -> Self {
        Self {
            pos: vec![],
            g: (0..n).map(|_| vec![]).collect(),
        }
    }

    /// Returns the edge with index `i` as assigned by [`add_edge`](Self::add_edge).
    ///
    /// # Panics
    ///
    /// Panics if `i` is out of bounds.
    ///
    /// # Complexity
    ///
    /// - $O(1)$
    pub fn get_edge(&self, i: usize) -> MinCostFlowEdge<T> {
        assert!(i < self.pos.len());
        let e = &self.g[self.pos[i].0][self.pos[i].1];
        let re = &self.g[e.to][e.rev];
        MinCostFlowEdge {
            from: self.pos[i].0,
            to: e.to,
            cap: e.cap + re.cap,
            flow: re.cap,
            cost: e.cost,
        }
    }

    /// Returns all edges in insertion order.
    ///
    /// # Complexity
    ///
    /// - $O(m)$ where $m$ is the number of edges.
    pub fn edges(&self) -> Vec<MinCostFlowEdge<T>> {
        let m = self.pos.len();
        let mut result = vec![];
        for i in 0..m {
            result.push(self.get_edge(i));
        }
        result
    }

    /// Adds a directed edge from `from` to `to` with capacity `cap` and cost
    /// `cost` per unit of flow. Returns its zero-based index.
    ///
    /// # Panics
    ///
    /// Panics if either endpoint is out of bounds, the endpoints are equal,
    /// or `cap` or `cost` is negative.
    ///
    /// # Complexity
    ///
    /// - $O(1)$ amortized
    pub fn add_edge(&mut self, from: usize, to: usize, cap: T, cost: T) -> usize {
        assert!(from < self.g.len());
        assert!(to < self.g.len());
        assert_ne!(from, to);
        assert!(cap >= T::zero());
        assert!(cost >= T::zero());

        self.pos.push((from, self.g[from].len()));

        let rev = self.g[to].len();
        self.g[from].push(_Edge { to, rev, cap, cost });

        let rev = self.g[from].len() - 1;
        self.g[to].push(_Edge {
            to: from,
            rev,
            cap: T::zero(),
            cost: -cost,
        });

        self.pos.len() - 1
    }

    /// Sends as much flow as possible from `source` to `sink`, up to
    /// `flow_limit`. Returns the amount sent and its minimum total cost.
    ///
    /// Equivalent to taking the last pair returned by [`slope`](Self::slope),
    /// with the same constraints and complexity.
    ///
    /// # Panics
    ///
    /// Panics if `source` or `sink` is out of bounds, or if they are equal.
    pub fn flow(&mut self, source: usize, sink: usize, flow_limit: T) -> (T, T) {
        self.slope(source, sink, flow_limit).pop().unwrap()
    }

    /// Returns the breakpoints of the minimum cost as a function of the
    /// flow sent from `source` to `sink`.
    ///
    /// Each pair is `(flow, total_cost)`. The list starts at `(0, 0)` and
    /// ends at the result of [`flow`](Self::flow) for the same input.
    /// Between consecutive pairs the cost per additional unit is constant.
    ///
    /// # Example
    ///
    /// ```
    /// use ac_library::MinCostFlowGraph;
    ///
    /// let mut graph = MinCostFlowGraph::new(3);
    /// graph.add_edge(0, 1, 1, 1);
    /// graph.add_edge(1, 2, 1, 1);
    /// graph.add_edge(0, 2, 2, 2);
    /// graph.add_edge(0, 2, 1, 5);
    ///
    /// // The first three units cost 2 each, so both paths form one segment.
    /// assert_eq!(graph.slope(0, 2, 5), vec![(0, 0), (3, 6), (4, 11)]);
    /// ```
    ///
    /// # Constraints
    ///
    /// - `flow_limit` must be nonnegative.
    /// - Neither `flow` nor `slope` has been called on this graph.
    ///
    /// # Panics
    ///
    /// Panics if `source` or `sink` is out of bounds, or if they are equal.
    ///
    /// # Complexity
    ///
    /// - $O((F + 1)(n + m \log(m + 1)))$ where $F$ is the flow sent,
    ///   $n$ is the number of vertices and $m$ is the number of edges.
    pub fn slope(&mut self, source: usize, sink: usize, flow_limit: T) -> Vec<(T, T)> {
        let n = self.g.len();
        assert!(source < n);
        assert!(sink < n);
        assert_ne!(source, sink);

        let mut dual = vec![T::zero(); n];
        let mut prev_v = vec![0; n];
        let mut prev_e = vec![0; n];
        let mut flow = T::zero();
        let mut cost = T::zero();
        let mut prev_cost_per_flow: Option<T> = None;
        let mut result = vec![(flow, cost)];
        while flow < flow_limit {
            if !self.refine_dual(source, sink, &mut dual, &mut prev_v, &mut prev_e) {
                break;
            }

            let mut c = flow_limit - flow;
            let mut v = sink;
            while v != source {
                c = std::cmp::min(c, self.g[prev_v[v]][prev_e[v]].cap);
                v = prev_v[v];
            }

            let mut v = sink;
            while v != source {
                self.g[prev_v[v]][prev_e[v]].cap -= c;
                let rev = self.g[prev_v[v]][prev_e[v]].rev;
                self.g[v][rev].cap += c;
                v = prev_v[v];
            }

            let d = -dual[source];
            flow += c;
            cost += d * c;
            if prev_cost_per_flow == Some(d) {
                assert!(result.pop().is_some());
            }
            result.push((flow, cost));
            prev_cost_per_flow = Some(d);
        }
        result
    }

    fn refine_dual(
        &self,
        source: usize,
        sink: usize,
        dual: &mut [T],
        pv: &mut [usize],
        pe: &mut [usize],
    ) -> bool {
        let n = self.g.len();
        let mut dist = vec![T::max_value(); n];
        let mut vis = vec![false; n];

        let mut que = std::collections::BinaryHeap::new();
        dist[source] = T::zero();
        que.push((std::cmp::Reverse(T::zero()), source));
        while let Some((_, v)) = que.pop() {
            if vis[v] {
                continue;
            }
            vis[v] = true;
            if v == sink {
                break;
            }

            for (i, e) in self.g[v].iter().enumerate() {
                if vis[e.to] || e.cap == T::zero() {
                    continue;
                }

                let cost = e.cost - dual[e.to] + dual[v];
                if dist[e.to] - dist[v] > cost {
                    dist[e.to] = dist[v] + cost;
                    pv[e.to] = v;
                    pe[e.to] = i;
                    que.push((std::cmp::Reverse(dist[e.to]), e.to));
                }
            }
        }

        if !vis[sink] {
            return false;
        }

        for v in 0..n {
            if !vis[v] {
                continue;
            }
            dual[v] -= dist[sink] - dist[v];
        }
        true
    }
}

#[derive(Clone, Debug)]
struct _Edge<T> {
    to: usize,
    rev: usize,
    cap: T,
    cost: T,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_min_cost_flow() {
        let mut graph = MinCostFlowGraph::new(4);
        graph.add_edge(0, 1, 2, 1);
        graph.add_edge(0, 2, 1, 2);
        graph.add_edge(1, 2, 1, 1);
        graph.add_edge(1, 3, 1, 3);
        graph.add_edge(2, 3, 2, 1);
        let (flow, cost) = graph.flow(0, 3, 2);
        assert_eq!(flow, 2);
        assert_eq!(cost, 6);
    }

    #[test]
    fn same_cost_paths() {
        // https://github.com/atcoder/ac-library/blob/300e66a7d73efe27d02f38133239711148092030/test/unittest/mincostflow_test.cpp#L83-L90
        let mut graph = MinCostFlowGraph::new(3);
        assert_eq!(0, graph.add_edge(0, 1, 1, 1));
        assert_eq!(1, graph.add_edge(1, 2, 1, 0));
        assert_eq!(2, graph.add_edge(0, 2, 2, 1));
        let expected = [(0, 0), (3, 3)];
        assert_eq!(expected[..], *graph.slope(0, 2, i32::MAX));
    }

    #[test]
    fn only_one_nonzero_cost_edge() {
        let mut graph = MinCostFlowGraph::new(3);
        assert_eq!(0, graph.add_edge(0, 1, 1, 1));
        assert_eq!(1, graph.add_edge(1, 2, 1, 0));
        let expected = [(0, 0), (1, 1)];
        assert_eq!(expected[..], *graph.slope(0, 2, i32::MAX));
    }
}
