use diesel::Queryable;
use serde::{Deserialize, Serialize};

pub fn add(left: usize, right: usize) -> usize {
    left + right
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, Clone, Queryable)]
pub struct Image {
    pub id: i32,
    pub title: String,
    pub path: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
