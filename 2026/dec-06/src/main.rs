use std::{collections::{HashMap, HashSet, VecDeque}, f64::MANTISSA_DIGITS};

struct Node {
    id: u64,
    linked: HashSet<u64>
}

fn main() {
    let input = aoc_utils::get_lines_str("input.txt")
        .map(|l| l.unwrap().to_string())
        .collect::<Vec<String>>();

    let results = p1(input);
    println!("p1: {}", results.0);
    let p1_coord = (30_i64, 47_i64);
    let p2_coord = (59_i64, 29_i64);
    let p3_coord = (35_i64, 56_i64);

    let path1 = find_path(1_u64, 2026_u64, &results.1);
    let path1_verts = get_verts(p1_coord.0, p1_coord.1, (path1.len()-1) as i64);
    println!("path: {} {:?}", path1.len(), path1);
    // println!("path1 v: {:?}", path1_verts);

    let path2 = find_path(2_u64, 2026_u64, &results.1);
    // let path2_verts = get_verts(59_i64, 29_i64, (path2.len()-1) as i64);
    println!("path: {} {:?}", path2.len(), path2);

    let path3 = find_path(3_u64, 2026_u64, &results.1);
    // let path3_verts = get_verts(35_i64, 56_i64, (path3.len()-1) as i64);
    println!("path: {} {:?}", path3.len(), path3);

    for vert in path1_verts {
        if (i64::abs(p1_coord.0 - p2_coord.0) + i64::abs(p1_coord.1 - p2_coord.1) <= (path2.len()-1) as i64) &&
           (i64::abs(p1_coord.0 - p3_coord.0) + i64::abs(p1_coord.1 - p3_coord.1) <= (path3.len()-1) as i64) {
               println!("vert matches: {:?}", vert);
        }
    }
}

fn get_verts(x: i64, y: i64, d: i64) -> Vec<(i64,i64)> {
    let mut out = Vec::new();
    for i in 0..d {
        let ne = (x+i, y+(d-i));
        let se = (x+(d-i), y-i);
        let sw = (x-i, y-(d-i));
        let nw = (x-(d-i), y+i);

        out.extend([ne, se, sw, nw]);
    }

    out
}

fn find_path(start: u64, end: u64, graph: &HashMap<u64, HashSet<u64>>) -> Vec<u64> {
    let mut path = HashSet::from([start]);
    let mut queue = VecDeque::from([start]);
    let mut temp = HashMap::<u64, u64>::new();

    while let Some(id) = queue.pop_front() {
        if id == end {
            let mut out = vec![end];
            let mut current = end;
            while let Some(&prev) = temp.get(&current) {
                out.push(prev);
                current = prev;
            }

            out.reverse();
            return out;
        }

        if let Some(neighbors) = graph.get(&id) {
            for &n in neighbors {
                if path.insert(n) {
                    temp.insert(n, id);
                    queue.push_back(n);
                }
            }
        }
    }

    // no path
    vec![]
}

fn get_node(line: &String) -> Node {
    let mut split = line.split("-");

    Node {
        id: split.next()
            .unwrap()
            .parse()
            .expect("NaN"),

        linked: split.next()
            .unwrap()
            .split(",")
            .map(|v| v.parse::<u64>().expect("NaN"))
            .collect()
    }
}

fn p1(input: Vec<String>) -> (u64,HashMap<u64,HashSet<u64>>) {
    let mut graph = HashMap::<u64,HashSet<u64>>::new();
    input.iter().for_each(|l| {
        let node = get_node(l);
        if graph.contains_key(&node.id) {
            graph.get_mut(&node.id).unwrap().extend(node.linked.clone());
            for v in node.linked {
                if graph.contains_key(&v) {
                    graph.get_mut(&v).unwrap().insert(node.id);
                } else {
                    graph.insert(v, HashSet::from([node.id]));
                }
            }
        } else {
            let iter = node.linked.iter();
            graph.insert(node.id, node.linked.clone());
            for v in iter {
                if graph.contains_key(&v) {
                    graph.get_mut(&v).unwrap().insert(node.id);
                } else {
                    graph.insert(*v, HashSet::from([node.id]));
                }
            }
        }
    });

    print(&graph);
    let full = graph.clone();

    let mut all = HashSet::<u64>::new();
    graph.keys().map(|k| *k).for_each(|k| { all.insert(k); });
    while all.len() > 1 {
        let mut edges = Vec::new();
        let set = all.clone();
        for k in set.iter() {
            if graph.get(&k).unwrap().len() < 4 {
                edges.push(k);
            }
        }

        for k in edges {
            all.remove(&k);
            let temp = graph.clone();
            let removals = temp.get(&k).unwrap();
            for r in removals {
                match graph.get_mut(r) {
                    Some(vec) => { vec.remove(k); },
                    None => (),
                }
            }
        }
    }

    (*all.iter().next().unwrap(), full)
}

fn print(graph: &HashMap<u64,HashSet<u64>>) {
    let mut keys = graph.keys().map(|k| *k).collect::<Vec<u64>>();
    keys.sort();
    let mut corners = Vec::new();
    let mut edges = Vec::new();

    for k in keys {
        let vec = graph.get(&k).unwrap();
        match vec.len() {
            2 => corners.push((k,vec)),
            3 => edges.push((k,vec)),
            _ => (),
        }
        println!("{} => {:?}", k, vec);
    }

    println!("edges: {} - {:?}", edges.len(), edges);
    println!("corners: {} - {:?}", corners.len(), corners);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_sample1() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3"
            .split("\n")
            .map(|s| s.to_string())
            .collect();

        assert_eq!(p1(input).0, 6);
    }
}