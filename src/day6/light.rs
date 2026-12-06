use std::str::FromStr;

#[derive(Debug, PartialEq, Clone)]
pub struct Light {
    pub id: i32,
    pub connected: Vec<i32>
}

#[derive(Debug, PartialEq, Eq)]
pub struct _ParseLightError;

impl FromStr for Light {
    type Err = _ParseLightError;

    fn from_str(s: &str) -> Result<Light, Self::Err> {
        let mut vals = s.split("-");
        let id: i32 = vals.next().unwrap().parse().unwrap();
        let connected: Vec<i32> = vals.next().unwrap().split(",").into_iter().map(|s| s.parse().unwrap()).collect();
        return Ok(Light { id, connected })
    }
}

impl Light {
    pub fn merge(&mut self, other: Self) {
        if self.id != other.id {
            return
        }
        self.connected.append(&mut other.connected.clone());
    }
}