use macroquad::prelude::*;

#[derive(Debug)]
pub struct CollisionInfo {
    pub down: f32,
    pub right: f32,
    pub left: f32,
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

pub struct Player {
    pub position: Vec2,
    pub health: f32,
    pub max_health: f32,
    pub name: String,
    pub shape: Vec2,
    pub speed: Vec2,
}

impl Player {
    fn draw(&self) {
        draw_line(
            self.position.x,
            self.position.y,
            self.position.x + self.speed.y,
            self.position.y - 30.0,
            10.0,
            PURPLE,
        );
    }
}

macro_rules! implement_collidable {
    (impl for $t:ty) => {
        impl Collidable for $t {
            fn position(&self) -> Vec2 {
                self.position
            }
            fn shape(&self) -> Vec2 {
                self.shape
            }
        }
    };
}

implement_collidable!(impl for Player);

pub struct Enemy {
    pub position: Vec2,
    pub health: f32,
    pub max_health: f32,
    pub name: String,
    pub shape: Vec2,
}

impl Collidable for Enemy {
    fn position(&self) -> Vec2 {
        self.position
    }
    fn shape(&self) -> Vec2 {
        self.shape
    }
}

impl Enemy {
    pub fn draw(&self, cam_x: f32) {
        if self.health > 0.0 {
            draw_line(
                self.position.x - cam_x,
                self.position.y,
                self.position.x - cam_x,
                self.position.y - self.max_health * 5.0,
                10.0,
                RED,
            );
            draw_line(
                self.position.x - cam_x,
                self.position.y,
                self.position.x - cam_x,
                self.position.y - self.health * 5.0,
                10.0,
                GREEN,
            );
        } else {
            draw_line(
                self.position.x - cam_x,
                self.position.y,
                self.position.x - cam_x - 30.0,
                self.position.y - 7.0,
                10.0,
                RED,
            );
        }
    }
    pub fn create(position: Vec2, health: f32, shape: Vec2, name: String) -> Enemy {
        Enemy {
            name,
            health,
            max_health: health,
            position,
            shape,
        }
    }
}

pub struct Bullet {
    pub position: Vec2,
    pub damage: f32,
    pub facing_right: bool,
    pub shape: Vec2,
}

impl Collidable for Bullet {
    fn position(&self) -> Vec2 {
        self.position
    }
    fn shape(&self) -> Vec2 {
        self.shape
    }
}

impl Bullet {
    pub fn create(position: Vec2, damage: f32, facing_right: bool, shape: Vec2) -> Bullet {
        Bullet {
            position,
            damage,
            facing_right,
            shape,
        }
    }
    pub fn advance(&mut self, step: f32) {
        match self.facing_right {
            true => self.position.x += step,
            false => self.position.x -= step,
        }
    }
}

pub trait Collidable {
    fn position(&self) -> Vec2;
    fn shape(&self) -> Vec2;

    fn detect_collision(&self, other: &impl Collidable) -> Vec2 {
        let dy = (self.position().y + self.shape().y) - (other.position().y + other.shape().y);
        let dx = (self.position().x + self.shape().x) - (other.position().x + other.shape().x);
        Vec2::new(dx.abs(), dy.abs())
    }
}
