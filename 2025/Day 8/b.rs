use std::cmp::Ordering;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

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

    // Performs a union and checks if all sets are in one union
    fn union_check_full_connectivity(&mut self, i: usize, j: usize) -> bool {
        self.union(i, j);
        let union_root = self.get_root(i);
        self.children_count[union_root] == self.root.len()
    }
}

fn get_pairs_sorted_by_dist(points: &Vec<Point>) -> Vec<PairDist> {
    let mut points_sorted = Vec::with_capacity((points.len() * (points.len() - 1)) / 2);

    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            let dist_sq = points[i].distance_sq(&points[j]);
            points_sorted.push(PairDist { dist_sq, i, j })
        }
    }

    points_sorted.sort_by(|a, b| a.dist_sq.cmp(&b.dist_sq));
    points_sorted
}

fn main() -> io::Result<()> {
    let reader = BufReader::new(File::open("input.txt")?);

    let points = reader
        .lines()
        .map(|line| Point::from_iter(line.unwrap().split(',')))
        .collect();

    let sorted_pairs: Vec<PairDist> = get_pairs_sorted_by_dist(&points);

    let mut wqu = WeightedQuickUnion::new(points.len());

    let mut found_result = false;
    for pair in sorted_pairs {
        if wqu.union_check_full_connectivity(pair.i, pair.j) {
            println!("{}", points[pair.i].x * points[pair.j].x);
            found_result = true;
            break;
        }
    }

    if !found_result {
        println!("Kruskal has been conclusively disproved and complete graphs are a hoax.");
    }

    Ok(())
}
