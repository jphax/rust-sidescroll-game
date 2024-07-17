use macroquad::prelude::*;

#[derive(Debug)]
pub struct CollisionInfo {
    pub down: f32,
    pub right: f32,
    pub left: f32,
}

pub struct Floor {
    pub pieces: [(f32, f32); 7],
}

impl Floor {
    pub fn get_default() -> Floor {
        Floor {
            pieces: [
                (200.0, 300.0),
                (700.0, 30.0),
                (1300.0, 160.0),
                (2000.0, 90.0),
                (1600.0, 15.0),
                (1000.0, 700.0),
                (200.0, 300.0),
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
    for piece in floor.pieces {
        let x1 = prev_end - cam_x;
        let x2 = prev_end - cam_x + piece.0;
        prev_end += piece.0;
        prev_height += piece.1;
        draw_line(
            x1,
            screen_height() - piece.1,
            x2,
            screen_height() - piece.1,
            5.0,
            BLUE,
        );
        draw_line(
            x1,
            screen_height() + prev_height,
            x1,
            screen_height() - piece.1,
            5.0,
            BLUE,
        );
        draw_line(
            x2,
            screen_height() + prev_height,
            x2,
            screen_height() - piece.1,
            5.0,
            BLUE,
        );
    }
}

pub fn detect_floor(position: &Vec2, cam_x: &f32, floor: [(f32, f32); 7]) -> CollisionInfo {
    let mut x = 0.0;
    let mut left = 0.0;
    let right;

    for (i, piece) in floor.iter().enumerate() {
        // is in this floor area
        if position.x + cam_x >= x && position.x + cam_x < x + piece.0 {
            draw_text(&x.to_string(), 20.0, 60.0, 20.0, DARKGRAY);
            if i > 0 {
                if let Some(prev) = floor.get(i - 1) {
                    if prev.1 > screen_height() - position.y {
                        left = (position.x + cam_x) - x;
                    } else {
                        left = 30.0;
                    }
                }
            } else {
                left = position.x;
            }
            if let Some(next) = floor.get(i + 1) {
                if next.1 > screen_height() - position.y {
                    right = x + piece.0 - (position.x + cam_x);
                } else {
                    right = 30.0;
                }
            } else {
                right = screen_width() - position.x;
            }
            let data = CollisionInfo {
                down: (screen_height() - piece.1) - position.y,
                right,
                left,
            };

            return data;
        }
        x += piece.0;
    }
    return CollisionInfo::new((0.0, 0.0, 0.0));
}
