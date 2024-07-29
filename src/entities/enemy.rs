use macroquad::math::Vec2;

use crate::ai::do_action;

use super::{draw_with_health, Action, Body, Collidable, Damageable, Life};

#[derive(PartialEq)]
pub struct Enemy {
    pub life: Life,
    pub name: String,
    pub attack_power: f32,
    pub body: Body,
}

impl Enemy {
    pub fn draw(&self, cam_x: f32) {
        draw_with_health(&self.body, cam_x, &self.life);
    }

    pub fn create(
        position: Vec2,
        health: f32,
        shape: (f32, f32),
        name: String,
        attack_power: f32,
    ) -> Enemy {
        Enemy {
            name,
            life: Life {
                health,
                max_health: health,
            },
            attack_power,
            body: Body::new(position, shape),
        }
    }

    pub fn move_self(&mut self, dxdy: Vec2) {
        if dxdy.x > 20.0 {
            do_action(self, Action::Right)
        } else if dxdy.x < -20.0 {
            do_action(self, Action::Right)
        }
    }
}

impl Collidable for Enemy {
    fn get_body(&self) -> &Body {
        &self.body
    }
}

impl Damageable for Enemy {
    fn get_life(&mut self) -> &mut Life {
        &mut self.life
    }

    fn take_damage(&mut self, damage: f32) {
        self.life.take_damage(damage);
        if !self.is_alive() {
            self.die();
        }
    }

    fn die(&mut self) -> String {
        self.body.shape = (self.body.shape.1, self.body.shape.0);
        String::from("Karel died.")
    }
}
