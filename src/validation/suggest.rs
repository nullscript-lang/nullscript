pub fn closest<'a>(word: &str, candidates: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let limit = match word.chars().count() {
        0..=2 => return None,
        3..=5 => 1,
        6..=9 => 2,
        _ => 3,
    };
    candidates
        .filter(|candidate| *candidate != word)
        .filter(|candidate| candidate.len().abs_diff(word.len()) <= limit)
        .map(|candidate| (distance(word, candidate), candidate))
        .filter(|(distance, _)| *distance <= limit)
        .min()
        .map(|(_, candidate)| candidate)
}

fn distance(left: &str, right: &str) -> usize {
    if left.eq_ignore_ascii_case(right) {
        return 0;
    }
    let left: Vec<char> = left.chars().collect();
    let right: Vec<char> = right.chars().collect();
    let mut before_previous = vec![0; right.len() + 1];
    let mut previous: Vec<usize> = (0..=right.len()).collect();
    for (row, first) in left.iter().enumerate() {
        let mut current = vec![row + 1];
        for (column, second) in right.iter().enumerate() {
            let replaced = previous[column] + usize::from(first != second);
            let mut best = replaced
                .min(previous[column + 1] + 1)
                .min(current[column] + 1);
            let is_swap =
                row > 0 && column > 0 && *first == right[column - 1] && left[row - 1] == *second;
            if is_swap {
                best = best.min(before_previous[column - 1] + 1);
            }
            current.push(best);
        }
        before_previous = std::mem::replace(&mut previous, current);
    }
    previous[right.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_small_mistakes() {
        let names = ["count", "total", "username"];
        assert_eq!(closest("cuont", names.into_iter()), Some("count"));
        assert_eq!(closest("userName", names.into_iter()), Some("username"));
        assert_eq!(closest("price", names.into_iter()), None);
        assert_eq!(closest("x", names.into_iter()), None);
    }
}
