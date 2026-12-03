use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    if let Ok(lines) = read_lines("./puzzle_input.txt") {
        // Consumes the iterator, returns an (Optional) String

        let mut vec_line: Vec<i32> = Vec::new();
        for line in lines.map_while(Result::ok) {
            vec_line.push(line.parse().unwrap());
        }

        let frequent_3 = top_k_frequent(&vec_line, 3);

        println!("{:?}", frequent_3);

        let total: i32 = frequent_3.iter().product();
        println!("{total}");

        let least_freaquent_3 = least_k_frequent(&vec_line, 3);
        println!("{:?}", least_freaquent_3);

        let total: i32 = least_freaquent_3.iter().product();

        println!("{total}");
    }
}

// The output is wrapped in a Result to allow matching on errors.
// Returns an Iterator to the Reader of the lines of the file.
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

fn top_k_frequent(nums: &[i32], k: usize) -> Vec<i32> {
    if k == 0 || nums.is_empty() {
        return Vec::new();
    }

    let mut counts: HashMap<i32, usize> = HashMap::new();
    for &n in nums {
        *counts.entry(n).or_default() += 1;
    }

    let mut heap = BinaryHeap::with_capacity(k + 1);
    for (num, count) in counts {
        heap.push(Reverse((count, num)));
        if heap.len() > k {
            heap.pop();
        }
    }

    heap.into_sorted_vec()
        .into_iter()
        .map(|Reverse((_, num))| num)
        .collect()
}

fn least_k_frequent(nums: &[i32], k: usize) -> Vec<i32> {
    if k == 0 || nums.is_empty() {
        return Vec::new();
    }

    let mut counts: HashMap<i32, usize> = HashMap::new();
    for &n in nums {
        *counts.entry(n).or_default() += 1;
    }

    let mut heap = BinaryHeap::with_capacity(k + 1);
    for (num, count) in counts {
        heap.push((count, num));
        if heap.len() > k {
            heap.pop();
        }
    }

    heap.into_sorted_vec()
        .into_iter()
        .map(|(_, num)| num)
        .collect()
}
