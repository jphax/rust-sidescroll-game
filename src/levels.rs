use macroquad::prelude::*;

#[derive(Debug)]
pub struct CollisionInfo {
    pub down: f32,
    pub right: f32,
    pub left: f32,
}

#[derive(Clone)]
pub struct FloorPiece {
    pub height: f32,
    pub length: f32,
}

impl FloorPiece {
    pub fn new(length: f32, height: f32) -> FloorPiece {
        FloorPiece { height, length }
    }
}

pub struct Floor {
    pub pieces: [FloorPiece; 7],
}

impl Floor {
    pub fn get_default() -> Floor {
        Floor {
            pieces: [
                FloorPiece::new(200.0, 300.0),
                FloorPiece::new(700.0, 30.0),
                FloorPiece::new(1300.0, 160.0),
                FloorPiece::new(2000.0, 90.0),
                FloorPiece::new(1600.0, 15.0),
                FloorPiece::new(1000.0, 700.0),
                FloorPiece::new(200.0, 300.0),
            ],
        }
    }
}

impl CollisionInfo {
    pub fn new(data: (f32, f32, f32)) -> CollisionInfo {
        return CollisionInfo {
            down: data.0,
            right: data.1,
            left: data.2,
        };
    }
}

pub fn draw_floor(floor: &Floor, cam_x: f32) {
    let mut prev_end = 0.0;
    let mut prev_height = 0.0;
    for piece in &floor.pieces {
        let x1 = prev_end - cam_x;
        let x2 = prev_end - cam_x + piece.length;
        prev_end += piece.length;
        prev_height += piece.height;
        draw_line(
            x1,
            screen_height() - piece.height,
            x2,
            screen_height() - piece.height,
            5.0,
            BLUE,
        );
        draw_line(
            x1,
            screen_height() + prev_height,
            x1,
            screen_height() - piece.height,
            5.0,
            BLUE,
        );
        draw_line(
            x2,
            screen_height() + prev_height,
            x2,
            screen_height() - piece.height,
            5.0,
            BLUE,
        );
    }
}

//TODO fix cam_x dependancy
pub fn detect_floor(position: &Vec2, floor: &[FloorPiece; 7]) -> CollisionInfo {
    let mut x = 0.0;
    let mut left = 0.0;
    let right;

    for (i, piece) in floor.iter().enumerate() {
        // is in this floor area
        if position.x >= x && position.x < x + piece.length {
            draw_text(&x.to_string(), 20.0, 60.0, 20.0, PURPLE);
            if i > 0 {
                if let Some(prev) = floor.get(i - 1) {
                    if prev.height > screen_height() - position.y {
                        left = position.x - x;
                    } else {
                        left = 30.0;
                    }
                }
            } else {
                left = position.x;
            }
            if let Some(next) = floor.get(i + 1) {
                if next.height > screen_height() - position.y {
                    right = x + piece.length - position.x;
                } else {
                    right = 30.0;
                }
            } else {
                right = screen_width() + x - position.x;
            }
            let data = CollisionInfo {
                down: (screen_height() - piece.height) - position.y,
                right,
                left,
            };

            return data;
        }
        x += piece.length;
    }
    return CollisionInfo::new((0.0, 0.0, 0.0));
}
