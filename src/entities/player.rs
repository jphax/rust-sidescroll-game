use macroquad::math::Vec2;

use super::{draw_with_health, Body, Collidable, Damageable, Life};

pub struct Player {
    pub life: Life,
    pub name: String,
    pub jumped: i32,
    pub max_jumps: i32,
    pub body: Body,
}

impl Player {
    pub fn draw(&self, cam_x: f32) {
        draw_with_health(&self.body, cam_x, &self.life)
    }

    pub fn new(name: String) -> Player {
        Player {
            name,
            life: Life {
                health: 6.0,
                max_health: 6.0,
            },
            jumped: 0,
            max_jumps: 2,
            body: Body::new(Vec2::new(50.0, 50.0), (10.0, 30.0), 12.0),
        }
    }
}

impl Damageable for Player {
    fn get_life(&mut self) -> &mut Life {
        &mut self.life
    }
    fn die(&mut self) -> String {
        self.body.shape = (self.body.shape.1, self.body.shape.0);
        String::from("you died")
    }

    fn take_damage(&mut self, damage: f32) {
        self.life.take_damage(damage);
        if !self.is_alive() {
            self.die();
        }
    }
}

impl Collidable for Player {
    fn get_body(&self) -> &Body {
        &self.body
    }
    fn get_mut_body(&mut self) -> &mut Body {
        &mut self.body
    }
}
