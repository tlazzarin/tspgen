use clap::Parser;
use rand::seq::IndexedRandom;
use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(about, long_about=None)]
struct Args {
    /// Number of clusters
    #[arg(short, long, default_value_t = 0)]
    clusters: u32,

    /// Probability that a point is in a cluster [0,1]
    #[arg(long, default_value_t = 0.67)]
    cluster_probability: f32,

    /// Radius of a cluster
    #[arg(short = 'r', long, default_value_t = 5.0)]
    cluster_radius: f32,

    /// Time it takes for a point to cool down (MeMoCo SPECIFIC)
    #[arg(long, default_value_t = 3)]
    cooldown_count: u32,

    /// Cooldown radius (MeMoCo SPECIFIC)
    #[arg(long, default_value_t = 4.0)]
    cooldown_radius: f32,

    /// Number of points
    points: u32,

    /// Stores the output in a file
    #[arg(short, long, value_name = "FILE")]
    output: Option<PathBuf>,

    /// Maximum allowed x value
    #[arg(short, default_value_t = 100.0)]
    x: f32,

    /// Maximum allowed y value
    #[arg(short, default_value_t = 50.0)]
    y: f32,
}

#[derive(Debug, Clone)]
struct Point {
    x: f32,
    y: f32,
}

fn generate_points(
    x_limit: f32,
    y_limit: f32,
    amount: u32,
    cluster_n: u32,
    cluster_prob: f32,
    cluster_radius: f32,
) -> Vec<Point> {
    let target = amount as usize;
    let mut seen = HashSet::with_capacity(target);
    let mut points = Vec::with_capacity(target);

    //Generare le posizioni dei cluster
    let mut clusters_pos: Vec<Point> = Vec::new();
    for _ in 0..cluster_n {
        clusters_pos.push(Point {
            x: rand::random_range(0.0..=x_limit),
            y: rand::random_range(0.0..=y_limit),
        });
    }

    while points.len() < amount as usize {
        let candidate: Point;
        if rand::random_range(0.0..1.0) <= cluster_prob.clamp(0.0, 1.0) && cluster_n > 0 {
            let chosen_cluster = clusters_pos.choose(&mut rand::rng()).unwrap();
            candidate = Point {
                x: (chosen_cluster.x
                    + rand::random_range(-cluster_radius / 2.0..=cluster_radius / 2.0))
                .clamp(0.0, x_limit),
                y: (chosen_cluster.y
                    + rand::random_range(-cluster_radius / 2.0..=cluster_radius / 2.0))
                .clamp(0.0, y_limit),
            };
        } else {
            candidate = Point {
                x: rand::random_range(0.0..=x_limit),
                y: rand::random_range(0.0..=y_limit),
            };
        }

        // Checks if the selected point already exists
        let key = (candidate.x.to_bits(), candidate.y.to_bits());
        if seen.insert(key) {
            points.push(candidate);
        }
    }

    points
}

fn to_tsp_format(points: Vec<Point>) -> String {
    let mut out = String::new();
    if points.is_empty() {
        return out;
    }
    let mut counter = 1;
    for point in points {
        let row = format!("{} {:.2} {:.2}\n", counter, point.x, point.y);
        counter += 1;
        out += &row;
    }
    // Remove the last \n
    out.pop();
    out.pop();
    out
}

fn main() -> std::io::Result<()> {
    let args = Args::parse();
    let points = generate_points(
        args.x,
        args.y,
        args.points,
        args.clusters,
        args.cluster_probability,
        args.cluster_radius,
    );
    let header = format!(
        "NAME: {}
DESCRIPTION: Generated for MeMoCo course
TYPE: TSP
DIMENSION: {}
COOLDOWN_COUNT: {}
COOLDOWN_RADIUS: {}
NODE_COORD_SECTION\n",
        "TSP-generated", args.points, args.cooldown_count, args.cooldown_radius
    );

    let buffer = header + &to_tsp_format(points) + &String::from("\nEOF\n");

    //if path is used, create a file and write in it, otherwise print on stdout
    let mut writer: Box<dyn Write> = match args.output {
        Some(path) => Box::new(BufWriter::new(File::create(path)?)),
        None => Box::new(BufWriter::new(io::stdout().lock())),
    };
    writer.write_all(buffer.as_bytes())?;
    Ok(())
}
