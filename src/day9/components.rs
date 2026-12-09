use std::str::FromStr;

use crate::components::Component::Obstruction;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Component {
    Obstruction,
    Vertical,
    Horizontal,
    UpRight,
    UpLeft,
    DownRight,
    DownLeft
}

impl Component {
    pub fn can_connect(&self, dir: (i64, i64)) -> i64 {
        match self {
            Component::Horizontal => {if dir.1 != 0 {1} else {-1}}
            Component::Vertical => {if dir.0 != 0 {1} else {-1}}
            Component::UpLeft => {if dir.0 == -1 || dir.1 == 1 {1} else {-1}} // 7
            Component::UpRight => {if dir.0 == -1 || dir.1 == -1 {1} else {-1}} // F
            Component::DownLeft => {if dir.0 == 1 || dir.1 == 1 {1} else {-1}} // J
            Component::DownRight => {if dir.0 == 1 || dir.1 == -1 {1} else {-1}} // L
            Component::Obstruction => {-1}
        }
    }

    // Must call can_connect before to make sure the direction is okay
    pub fn redirect(&self, dir: (i64, i64)) -> (i64, i64) {
        match self {
            Component::Horizontal => {dir}
            Component::Vertical => {dir}
            Component::UpLeft => {if dir.0 == -1 {(0, -1)} else {(-1, 0)}} // 7
            Component::UpRight => {if dir.0 == -1 {(0, 1)} else {(-1, 0)}} // F
            Component::DownLeft => {if dir.0 == 1 {(0, -1)} else {(1, 0)}} // J
            Component::DownRight => {if dir.0 == 1 {(0, 1)} else {(1, 0)}} // L
            Component::Obstruction => {(0,0)} // Stuck
        }
    }

    // 0 - Down, 1 - Right, 2 - Up, 3 - Left
    pub fn fits(&self, connectors: &Vec<i64>) -> bool {
        match self {
            Component::Horizontal => {connectors[0] != 1 && connectors[1] != -1 && connectors[2] != 1 && connectors[3] != -1}
            Component::Vertical => {connectors[0] != -1 && connectors[1] != 1 && connectors[2] != -1 && connectors[3] != 1}
            Component::UpLeft => {connectors[0] != -1 && connectors[1] != 1 && connectors[2] != 1 && connectors[3] != -1} // 7
            Component::UpRight => {connectors[0] != -1 && connectors[1] != -1 && connectors[2] != 1 && connectors[3] != 1} // F
            Component::DownLeft => {connectors[0] != 1 && connectors[1] != 1 && connectors[2] != -1 && connectors[3] != -1} // J
            Component::DownRight => {connectors[0] != 1 && connectors[1] != -1 && connectors[2] != -1 && connectors[3] != 1} // L
            _ => false
        }
    }

    pub fn print_time(&self, pos: &(i64, i64)) -> i64 {
        (1 + pos.0 + pos.1*1000) * match self {
            Component::Vertical => {2}
            Component::Horizontal => {3}
            Component::UpRight => {5}
            Component::UpLeft => {7}
            Component::DownRight => {11}
            Component::DownLeft => {13}
            _ => {0}
        }
    }

    // 0 - Down, 1 - Right, 2 - Up, 3 - Left
    pub fn from_obstructions(dirs: (usize, usize)) -> Component {
        match dirs {
            (0,1) => Component::DownLeft,
            (0,2) => Component::Horizontal,
            (0,3) => Component::DownRight,
            (1,2) => Component::UpLeft,
            (1,3) => Component::Vertical,
            (2,3) => Component::UpRight,
            _ => Component::Obstruction
        }
    }

    // 0 - Down, 1 - Right, 2 - Up, 3 - Left
    pub fn from_connections(dirs: (usize, usize)) -> Component {
        match dirs {
            (0,1) => Component::UpRight,
            (0,2) => Component::Vertical,
            (0,3) => Component::UpLeft,
            (1,2) => Component::DownRight,
            (1,3) => Component::Horizontal,
            (2,3) => Component::DownLeft,
            _ => Component::Obstruction
        }
    }

    pub fn all_pieces() -> Vec<Component> {
        vec![Component::Vertical, Component::Horizontal, Component::UpRight, Component::UpLeft, Component::DownRight, Component::DownLeft]
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParseComponentError;

impl FromStr for Component {
    type Err = ParseComponentError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "#" => {Ok(Component::Obstruction)}
            "|" => {Ok(Component::Vertical)}
            "-" => {Ok(Component::Horizontal)}
            "F" => {Ok(Component::UpRight)}
            "7" => {Ok(Component::UpLeft)}
            "L" => {Ok(Component::DownRight)}
            "J" => {Ok(Component::DownLeft)}
            _ => {Err(ParseComponentError)}
        }
    }
}

impl ToString for Component {
    fn to_string(&self) -> String {
        match self {
            Component::Obstruction => "#".to_string(),
            Component::Vertical => "|".to_string(),
            Component::Horizontal => "-".to_string(),
            Component::UpRight => "F".to_string(),
            Component::UpLeft => "7".to_string(),
            Component::DownRight => "L".to_string(),
            Component::DownLeft => "J".to_string()
        }
    } 
}