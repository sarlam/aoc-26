use std::collections::HashMap;
use std::error::Error;

fn analyze_ids_frequencies(ids: Vec<u32>) -> Result<HashMap<u32, u16>, Box<dyn Error>> {
    let mut result: HashMap<u32, u16> = HashMap::new();

    for i in ids.into_iter() {
        *result.entry(i).or_insert(0) += 1;
    }

    Ok(result)
}

fn get_n_frequent_ids(n: usize, ids: Vec<u32>) -> Result<Vec<u32>, Box<dyn Error>> {
    match analyze_ids_frequencies(ids) {
        Ok(freqencies) => {
            let mut freq_vec: Vec<(&u32, &u16)> = freqencies.iter().collect();
            freq_vec.sort_by(|a, b| a.1.cmp(b.1).reverse());
            let size: usize = if freq_vec.len() < n {
                freq_vec.len()
            } else {
                n
            };

            Ok(freq_vec[..size].iter().map(|a| *a.0).collect())
        }
        Err(e) => Err(e),
    }
}

pub fn multiply_n_frequent_ids(n: usize, ids: Vec<u32>) -> Result<u32, Box<dyn Error>> {
    match get_n_frequent_ids(n, ids) {
        Ok(result) => match result.into_iter().reduce(|a, b| a * b) {
            Some(multiplied) => Ok(multiplied),
            None => Ok(0),
        },
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    static INPUT: [u32; 10] = [10, 20, 10, 30, 10, 15, 20, 10, 30, 25];

    #[test]
    fn ids_frequencies() {
        let result = analyze_ids_frequencies(INPUT.to_vec());

        assert_eq!(
            result.unwrap(),
            HashMap::from([(10, 4), (20, 2), (30, 2), (15, 1), (25, 1)])
        )
    }

    #[test]
    fn get_3_frequent_ids() {
        let result = get_n_frequent_ids(3, INPUT.to_vec());
        assert_eq!(result.unwrap(), Vec::from([10, 30, 20]));

        let result2 = get_n_frequent_ids(3, vec![10, 10, 20]);
        assert_eq!(result2.unwrap(), Vec::from([10, 20]));
    }

    #[test]
    fn multiply_3_frequent_id() {
        let result = multiply_n_frequent_ids(3, INPUT.to_vec());
        assert_eq!(result.unwrap(), 10 * 20 * 30);
    }
}
