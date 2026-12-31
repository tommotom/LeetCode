impl Solution {
    pub fn find_center(edges: Vec<Vec<i32>>) -> i32 {
        let mut seen = vec![false; edges.len() + 1];
        for edge in edges {
            let (u, v) = (edge[0] as usize - 1, edge[1] as usize - 1);
            if seen[u] {
                return edge[0];
            }
            seen[u] = true;

            if seen[v] {
                return edge[1];
            }
            seen[v] = true;
        }
        0
    }
}
