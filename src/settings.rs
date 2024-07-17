pub struct Config {
    pub friction: f32,
    pub air_friction: f32,
    pub gravity: f32,
    pub cam_x: f32,
}

impl Config {
    pub fn default() -> Config {
        Config {
            friction: 1.0,
            air_friction: 2.0,
            gravity: 1.01,
            cam_x: 0.1,
        }
    }
}
