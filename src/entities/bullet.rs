use macroquad::prelude::*;

use super::{Body, Collidable};

pub struct Bullet {
    pub body: Body,
    pub damage: f32,
}

impl Collidable for Bullet {
    fn get_body(&self) -> &Body {
        &self.body
    }
    fn get_mut_body(&mut self) -> &mut Body {
        &mut self.body
    }
}

impl Bullet {
    pub fn create(position: Vec2, damage: f32, facing_right: bool, shape: (f32, f32)) -> Bullet {
        Bullet {
            body: Body {
                ducked: false,
                facing_right,
                position,
                shape,
                is_on_floor: false,
                speed: Vec2::new(0.0, 0.0),
                top_speed: 12.0,
            },
            damage,
        }
    }

    pub fn advance(&mut self, step: f32) {
        match self.body.facing_right {
            true => self.body.position.x += step,
            false => self.body.position.x -= step,
        }
    }

    pub fn draw(&self, cam_x: f32) {
        draw_line(
            self.body.position.x - cam_x - self.body.shape.0 / 2.0,
            self.body.position.y,
            self.body.position.x - cam_x + self.body.shape.1 / 2.0,
            self.body.position.y,
            10.0,
            WHITE,
        );
    }
}
