use std::ops;

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy, PartialOrd, Ord)]
pub struct Point2D {
    pub x: i32,
    pub y: i32,
}

pub const NORTH: Point2D = Point2D { x: 0, y: -1 };
pub const SOUTH: Point2D = Point2D { x: 0, y: 1 };
pub const WEST: Point2D = Point2D { x: -1, y: 0 };
pub const EAST: Point2D = Point2D { x: 1, y: 0 };

pub const NORTH_WEST: Point2D = Point2D { x: -1, y: -1 };
pub const NORTH_EAST: Point2D = Point2D { x: 1, y: -1 };
pub const SOUTH_WEST: Point2D = Point2D { x: -1, y: 1 };
pub const SOUTH_EAST: Point2D = Point2D { x: 1, y: 1 };

pub const DIRECTIONS: [Point2D; 4] = [NORTH, EAST, SOUTH, WEST];
pub const ALL_DIRECTIONS: [Point2D; 8] = [
    NORTH,
    EAST,
    SOUTH,
    WEST,
    NORTH_EAST,
    NORTH_WEST,
    SOUTH_EAST,
    SOUTH_WEST,
];

impl Point2D {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn from_tuple(tuple: (usize, usize)) -> Self {
        Self { x: tuple.0 as i32, y: tuple.1 as i32 }
    }

    pub fn add(&self, other: &Point2D) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }

    pub fn sub(&self, other: &Point2D) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }

    pub fn neighbors(&self) -> Vec<Point2D> {
        vec![
            self.add(&NORTH),
            self.add(&SOUTH),
            self.add(&WEST),
            self.add(&EAST),
        ]
    }

    pub fn all_neighbors(&self) -> Vec<Point2D> {
        vec![
            self.add(&NORTH_WEST),
            self.add(&NORTH),
            self.add(&NORTH_EAST),
            self.add(&WEST),
            self.add(&EAST),
            self.add(&SOUTH_WEST),
            self.add(&SOUTH),
            self.add(&SOUTH_EAST),
        ]
    }

    pub fn manhattan_distance(&self, other: &Point2D) -> i32 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }

    pub fn rotate_clockwise(&self) -> Point2D {
        match *self {
            NORTH => EAST,
            EAST => SOUTH,
            SOUTH => WEST,
            WEST => NORTH,
            _ => panic!("Invalid rotation"),
        }
    }
}

impl ops::Add<Point2D> for Point2D {
    type Output = Point2D;

    fn add(self, other: Point2D) -> Point2D {
        Point2D {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl ops::Sub<Point2D> for Point2D {
    type Output = Point2D;

    fn sub(self, other: Point2D) -> Point2D {
        Point2D {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl ops::AddAssign<Point2D> for Point2D {
    fn add_assign(&mut self, other: Point2D) {
        self.x += other.x;
        self.y += other.y;
    }
}

impl ops::SubAssign<Point2D> for Point2D {
    fn sub_assign(&mut self, other: Point2D) {
        self.x -= other.x;
        self.y -= other.y;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_points() {
        let point = Point2D::new(1, 2);
        let other = Point2D::new(3, 4);
        let result = point.add(&other);
        assert_eq!(result, Point2D::new(4, 6));
    }

    #[test]
    fn points_are_equal() {
        let point = Point2D::new(1, 2);
        let other = Point2D::new(1, 2);
        assert_eq!(point, other);
    }

    #[test]
    fn points_are_not_equal() {
        let point = Point2D::new(1, 2);
        let other = Point2D::new(3, 4);
        assert_ne!(point, other);
    }

    #[test]
    fn manhattan_distance() {
        let point = Point2D::new(1, 2);
        let other = Point2D::new(3, 4);
        assert_eq!(point.manhattan_distance(&other), 4);
    }

    #[test]
    fn pair_of_points() {
        let point = Point2D::new(1, 2);
        let other = Point2D::new(3, 4);
        let pair = (point, other);
        let another_pair = (point, other);
        let reverse_pair = (other, point);
        assert_eq!(pair, another_pair);
        assert_ne!(pair, reverse_pair);
    }
}