use std::time::Instant;

pub fn main(input: &str, is_optimized: bool) {
    if is_optimized {
        let _ = optimized(input);
    } else {
        let part_one_start_time = Instant::now();
        let part_one_answer = part_one(input);
        let part_one_duration = part_one_start_time.elapsed();
        println!("Part One Answer: {part_one_answer:?}");
        println!("Part One Duration: {part_one_duration:?}");

        let part_two_start_time = Instant::now();
        let part_two_answer = part_two(input);
        let part_two_duration = part_two_start_time.elapsed();
        println!("Part Two Answer: {part_two_answer:?}");
        println!("Part Two Duration: {part_two_duration:?}");
    }
}

fn part_one(input: &str) -> i32 {
    let parts: Vec<&str> = input.split("\n\n").collect();

    let ranges: Vec<Vec<i64>> = parts[0].split("\n")
        .collect::<Vec<&str>>()
        .iter()
        .map(|range| {
            range.split("-")
                .collect::<Vec<&str>>()
                .iter()
                .map(|i| {
                    i.parse::<i64>()
                })
                .filter_map(|res| res.ok())
                .collect()
        })
        .collect();
    let ingredients: Vec<i64> = parts[1].split("\n")
        .collect::<Vec<&str>>()
        .iter()
        .map(|i| {
            i.parse::<i64>()
        })
        .filter_map(|res| res.ok())
        .collect();

    let mut fresh_ingredients: i32 = 0;

    ingredients.iter().for_each(|ingredient| {
        for range in &ranges {
            if ingredient >= &range[0] && ingredient <= &range[1] {
                fresh_ingredients += 1;
                break;
            }
        }
    });

    fresh_ingredients
}

fn part_two(input: &str) -> i64 {
    let mut ranges: Vec<Vec<i64>> = input.split("\n\n")
        .collect::<Vec<&str>>()[0]
        .split("\n")
        .collect::<Vec<&str>>()
        .iter()
        .map(|range| {
            range.split("-")
                .collect::<Vec<&str>>()
                .iter()
                .map(|i| {
                    i.parse::<i64>()
                })
                .filter_map(|res| res.ok())
                .collect()
        })
        .collect();

    ranges.sort_by_key(|r| r[0]);

    let mut final_ranges: Vec<Vec<i64>> = Vec::new();

    let mut current_merged_range: Vec<i64> = ranges[0].clone();

    for next_range in ranges.into_iter().skip(1) {
        if next_range[0] <= current_merged_range[1] {
            if next_range[1] > current_merged_range[1] {
                current_merged_range[1] = next_range[1];
            }
        } else {
            final_ranges.push(current_merged_range);
            current_merged_range = next_range;
        }
    }

    final_ranges.push(current_merged_range);

    let mut valid_ingredients: i64 = 0;

    final_ranges.iter().for_each(|range| {
        valid_ingredients += range[1] - range[0] + 1; // Add one to be inclusive
    });

    valid_ingredients
}

fn optimized(input: &str) {
    let parts: Vec<&str> = input.split("\n\n").collect();

    // === Part 2 ===

    let mut ranges: Vec<Vec<i64>> = parts[0]
        .split("\n")
        .collect::<Vec<&str>>()
        .iter()
        .map(|range| {
            range.split("-")
                .collect::<Vec<&str>>()
                .iter()
                .map(|i| {
                    i.parse::<i64>()
                })
                .filter_map(|res| res.ok())
                .collect()
        })
        .collect();

    ranges.sort_by_key(|r| r[0]);

    let mut final_ranges: Vec<Vec<i64>> = Vec::new();

    let mut current_merged_range: Vec<i64> = ranges[0].clone();

    for next_range in ranges.clone().into_iter().skip(1) {
        if next_range[0] <= current_merged_range[1] {
            if next_range[1] > current_merged_range[1] {
                current_merged_range[1] = next_range[1];
            }
        } else {
            final_ranges.push(current_merged_range);
            current_merged_range = next_range;
        }
    }

    final_ranges.push(current_merged_range);

    let mut valid_ingredients: i64 = 0;

    final_ranges.iter().for_each(|range| {
        valid_ingredients += range[1] - range[0] + 1; // Add one to be inclusive
    });

    // === Part 1 ===

    let ingredients: Vec<i64> = parts[1].split("\n")
        .collect::<Vec<&str>>()
        .iter()
        .map(|i| {
            i.parse::<i64>()
        })
        .filter_map(|res| res.ok())
        .collect();

    let mut fresh_ingredients: i32 = 0;

    ingredients.iter().for_each(|ingredient| {
        for range in &ranges {
            if ingredient >= &range[0] && ingredient <= &range[1] {
                fresh_ingredients += 1;
                break;
            }
        }
    });

    println!("Optimized Part 1: {fresh_ingredients:?}");
    println!("Optimized Part 2: {valid_ingredients:?}");
}
