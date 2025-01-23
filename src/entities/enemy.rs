use super::{bullet::Bullet, draw_with_health, Body, Collidable, Damageable, Life};
use crate::ai::{decide_action, do_action};
use macroquad::math::Vec2;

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

    pub fn shoot(&self, bullets: &mut Vec<Option<Bullet>>) {
        let mut pos = self.body.position.clone();
        pos.y -= 10.0;
        bullets.push(Some(Bullet::create(
            pos,
            1.0,
            self.body.facing_right,
            (5.0, 5.0),
        )));
    }

    pub fn create(
        position: Vec2,
        health: f32,
        shape: (f32, f32),
        name: String,
        attack_power: f32,
        top_speed: f32,
    ) -> Enemy {
        Enemy {
            name,
            life: Life {
                health,
                max_health: health,
            },
            attack_power,
            body: Body::new(position, shape, top_speed),
        }
    }

    pub fn move_self(&mut self, dxdy: Vec2, bullets: &mut Vec<Option<Bullet>>) {
        do_action(self, decide_action(dxdy, self.body.facing_right), bullets)
    }
}

impl Collidable for Enemy {
    fn get_body(&self) -> &Body {
        &self.body
    }
    fn get_mut_body(&mut self) -> &mut Body {
        &mut self.body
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
