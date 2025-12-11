use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

const CLOSEST_PAIRS_COUNT: usize = 1000;

// Constructoring and storing a 3-dimensional point
struct Point {
    x: i64,
    y: i64,
    z: i64,
}

impl Point {
    fn from_iter<'a>(mut iter: impl Iterator<Item = &'a str>) -> Self {
        Self {
            x: iter.next().unwrap().parse().unwrap(),
            y: iter.next().unwrap().parse().unwrap(),
            z: iter.next().unwrap().parse().unwrap(),
        }
    }

    // Squared Euclidian distance
    fn distance_sq(&self, other: &Point) -> i64 {
        (self.x - other.x).pow(2) + (self.y - other.y).pow(2) + (self.z - other.z).pow(2)
    }
}

// Storing indices to two 3D points, the squared Euclidian distance between them, and defining ordering
struct PairDist {
    dist_sq: i64,
    i: usize,
    j: usize,
}

impl Ord for PairDist {
    fn cmp(&self, other: &Self) -> Ordering {
        self.dist_sq.cmp(&other.dist_sq)
    }
}

impl PartialOrd for PairDist {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for PairDist {
    fn eq(&self, other: &Self) -> bool {
        self.dist_sq == other.dist_sq
    }
}

impl Eq for PairDist {}

// Weighted quick-union
struct WeightedQuickUnion {
    root: Vec<usize>,
    children_count: Vec<usize>,
}

impl WeightedQuickUnion {
    fn new(capacity: usize) -> Self {
        WeightedQuickUnion {
            root: (0..capacity).collect(),
            children_count: vec![1; capacity]
        }
    }

    // with path compression
    fn get_root(&mut self, mut i: usize) -> usize {
        while i != self.root[i] {
            self.root[i] = self.root[self.root[i]];
            i = self.root[i];
        }

        i
    }

    fn union(&mut self, i: usize, j: usize) {
        let i_root = self.get_root(i);
        let j_root = self.get_root(j);

        if i_root != j_root {
            if self.children_count[i_root] >= self.children_count[j_root] {
                self.root[j_root] = i_root;
                self.children_count[i_root] += self.children_count[j_root];
            } else {
                self.root[i_root] = j_root;
                self.children_count[j_root] += self.children_count[i_root];
            }
        }
    }

    // Get product of top-three unions
    fn top_three_product(&mut self) -> usize {
        // using one as values will be multiplied
        let mut first = 1;
        let mut second = 1;
        let mut third = 1;

        for i in 0..self.root.len() {
            if i != self.root[i] {
                continue;
            }

            let child_count = self.children_count[i];

            if child_count > first {
                third = second;
                second = first;
                first = child_count;
            } else if child_count > second {
                third = second;
                second = child_count;
            } else if child_count > third {
                third = child_count;
            }
        }

        first * second * third
    }
}

fn get_closest_pairs(points: &Vec<Point>, capacity: usize) -> Vec<PairDist> {
    let mut heap = BinaryHeap::with_capacity(capacity);

    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            let dist_sq = points[i].distance_sq(&points[j]);
            if heap.len() < capacity {
                heap.push(PairDist { dist_sq, i, j })
            } else if dist_sq < heap.peek().unwrap().dist_sq {
                heap.pop();
                heap.push(PairDist { dist_sq, i, j })
            }
        }
    }

    let mut close_pairs: Vec<PairDist> = heap.into_vec();
    close_pairs.sort_by(|a, b| a.dist_sq.partial_cmp(&b.dist_sq).unwrap());
    close_pairs
}

fn main() -> io::Result<()> {
    let reader = BufReader::new(File::open("input.txt")?);

    let points = reader
        .lines()
        .map(|line| Point::from_iter(line.unwrap().split(',')))
        .collect();

    let close_pairs: Vec<PairDist> = get_closest_pairs(&points, CLOSEST_PAIRS_COUNT);

    let mut wqu = WeightedQuickUnion::new(points.len());

    for pair in close_pairs {
        wqu.union(pair.i, pair.j);
    }

    println!("{}", wqu.top_three_product());

    Ok(())
}
