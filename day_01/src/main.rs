use std::collections::HashMap;

fn get_min_three(mut scores: HashMap<i32, usize>) -> Vec<i32> {
    let mut res: Vec<i32> = Vec::new();

    for _ in 0..3 {
        let Some((&number, _score)) = scores
            .iter()
            .min_by_key(|(_, score)| **score)
        else {
            break;
        };
        res.push(number);
        scores.remove(&number);
    }

    return res;
}


fn get_max_three(mut scores: HashMap<i32, usize>) -> Vec<i32> {
    let mut res: Vec<i32> = Vec::new();

    for _ in 0..3 {
        let Some((&number, _score)) = scores
            .iter()
            .max_by_key(|(_, score)| **score)
        else {
            break;
        };
        res.push(number);
        scores.remove(&number);
    }

    return res;
}


fn count_numbers(content: &str) -> HashMap<i32, usize> {
    let mut scores: HashMap<i32, usize> = HashMap::new();

    for line in content.lines() {
        match line.parse::<i32>() {
            Ok(number) => {
                *scores.entry(number).or_insert(0) += 1;
            }
            Err(_) => {
                println!("Ligne ignorée : {}", line);
            }
        }
    }

    return scores;
}


fn extract_max_numbers(content: &str) -> Vec<i32> {
    let scores = count_numbers(content);
    get_max_three(scores)
}

fn extract_min_numbers(content: &str) -> Vec<i32> {
    let scores = count_numbers(content);
    get_min_three(scores)
}


fn main() {
    let content = std::fs::read_to_string("./input.txt")
        .expect("File error");
        
    let max_numbers = extract_max_numbers(&content);
    let max_result : i32 = max_numbers.iter().product();
    println!("Max : {}", max_result);
    
    let min_numbers = extract_min_numbers(&content);
    let min_result : i32 = min_numbers.iter().product();
    println!("Min : {}", min_result);
}
