pub fn closest<'a>(word: &str, candidates: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let limit = match word.chars().count() {
        0..=2 => return None,
        3..=5 => 1,
        6..=9 => 2,
        _ => 3,
    };
    let wanted: Vec<char> = word.chars().collect();
    let mut comparison = Comparison::default();
    candidates
        .filter(|candidate| candidate.len().abs_diff(word.len()) <= limit && *candidate != word)
        .filter_map(|candidate| {
            comparison
                .distance(&wanted, candidate, limit)
                .map(|distance| (distance, candidate))
        })
        .min()
        .map(|(_, candidate)| candidate)
}

#[derive(Default)]
struct Comparison {
    candidate: Vec<char>,
    before_previous: Vec<usize>,
    previous: Vec<usize>,
    current: Vec<usize>,
}

impl Comparison {
    fn distance(&mut self, wanted: &[char], candidate: &str, limit: usize) -> Option<usize> {
        self.candidate.clear();
        self.candidate.extend(candidate.chars());
        let is_other_case = wanted.len() == self.candidate.len()
            && wanted
                .iter()
                .zip(&self.candidate)
                .all(|(first, second)| first.eq_ignore_ascii_case(second));
        if is_other_case {
            return Some(0);
        }
        let width = self.candidate.len();
        self.before_previous.clear();
        self.before_previous.resize(width + 1, 0);
        self.previous.clear();
        self.previous.extend(0..=width);
        for (row, first) in wanted.iter().enumerate() {
            self.current.clear();
            self.current.push(row + 1);
            for (column, second) in self.candidate.iter().enumerate() {
                let replaced = self.previous[column] + usize::from(first != second);
                let mut best = replaced
                    .min(self.previous[column + 1] + 1)
                    .min(self.current[column] + 1);
                let is_swap = row > 0
                    && column > 0
                    && *first == self.candidate[column - 1]
                    && wanted[row - 1] == *second;
                if is_swap {
                    best = best.min(self.before_previous[column - 1] + 1);
                }
                self.current.push(best);
            }
            if self.current.iter().min()? > &limit {
                return None;
            }
            std::mem::swap(&mut self.before_previous, &mut self.previous);
            std::mem::swap(&mut self.previous, &mut self.current);
        }
        Some(self.previous[width]).filter(|distance| *distance <= limit)
    }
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
