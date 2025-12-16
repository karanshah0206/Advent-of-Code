use std::collections::{BTreeSet, HashMap};
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let reader = BufReader::new(File::open("input.txt")?);

    let points: Vec<(i64, i64)> = reader
        .lines()
        .filter_map(|line| {
            line.unwrap()
                .split_once(',')
                .map(|coord| (coord.0.parse().unwrap(), coord.1.parse().unwrap()))
        })
        .collect();

    let unique_x: Vec<i64> = points
        .iter()
        .map(|p| p.0)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();

    let unique_y: Vec<i64> = points
        .iter()
        .map(|p| p.1)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();

    let compressed_x_map: HashMap<i64, usize> =
        unique_x.iter().enumerate().map(|(i, &x)| (x, i)).collect();

    let compressed_y_map: HashMap<i64, usize> =
        unique_y.iter().enumerate().map(|(i, &y)| (y, i)).collect();

    let compressed_grid: Vec<Vec<i64>> = (0..(unique_y.len() - 1))
        .map(|y| {
            (0..(unique_x.len() - 1))
                .map(|x| {
                    let mid_x = (unique_x[x] + unique_x[x + 1]) as f32 / 2.0;
                    let mid_y = (unique_y[y] + unique_y[y + 1]) as f32 / 2.0;

                    let mut inside_polygon = false;
                    let mut j = points.len() - 1;

                    for i in 0..points.len() {
                        let (x_i, y_i) = points[i];
                        let (x_j, y_j) = points[j];

                        if (y_i > mid_y as i64) != (y_j > mid_y as i64)
                            && mid_x
                                < (x_j - x_i) as f32 * (mid_y - y_i as f32) / (y_j - y_i) as f32
                                    + x_i as f32
                        {
                            inside_polygon = !inside_polygon;
                        }

                        j = i;
                    }

                    if inside_polygon { 0 } else { 1 }
                })
                .collect()
        })
        .collect();

    let mut prefix_sums = vec![vec![0i64; unique_x.len()]; unique_y.len()];
    for y in 0..(unique_y.len() - 1) {
        for x in 0..(unique_x.len() - 1) {
            prefix_sums[y + 1][x + 1] = prefix_sums[y][x + 1] + prefix_sums[y + 1][x]
                - prefix_sums[y][x]
                + compressed_grid[y][x];
        }
    }

    let result = (0..points.len())
        .flat_map(|i| (i + 1..points.len()).map(move |j| (i, j)))
        .filter_map(|(i, j)| {
            let point_1 = points[i];
            let point_2 = points[j];

            let min_x = point_1.0.min(point_2.0);
            let max_x = point_1.0.max(point_2.0);
            let min_y = point_1.1.min(point_2.1);
            let max_y = point_1.1.max(point_2.1);

            let min_x_pos = compressed_x_map[&min_x];
            let max_x_pos = compressed_x_map[&max_x];
            let min_y_pos = compressed_y_map[&min_y];
            let max_y_pos = compressed_y_map[&max_y];

            let area = (max_x - min_x + 1) * (max_y - min_y + 1);

            if area > 0
                && prefix_sums[max_y_pos][max_x_pos]
                    - prefix_sums[min_y_pos][max_x_pos]
                    - prefix_sums[max_y_pos][min_x_pos]
                    + prefix_sums[min_y_pos][min_x_pos]
                    == 0
            {
                Some(area)
            } else {
                None
            }
        })
        .max()
        .unwrap_or(0);

    println!("{}", result);

    Ok(())
}
