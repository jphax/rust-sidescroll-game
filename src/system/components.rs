use std::any::Any;

#[derive(Debug, Clone)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone)]
pub struct Velocity {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone)]
pub struct Health {
    pub current: f32,
    pub maximum: f32,
}

#[derive(Debug)]
pub struct Body {
    pub ducked: bool,
    pub shape: (f32, f32),
    pub is_on_floor: bool,
    pub facing: Facing
}

#[derive(Debug)]
pub struct AIState {
    pub attitude: Attitude
}

#[derive(Debug)]
pub enum Attitude {
    Neutral,
    Hostile,
    Friendly
}

#[derive(Debug)]
pub enum Facing {
   Left,
   Right 
}

#[derive(Debug)]
pub struct Name(&'static str);

// 
// #[derive(Debug)]
// pub struct TestEntity((
//     Option<Position>, 
//     Option<Velocity>, 
//     Option<Health>,
//     Option<Body>,
//     Option<AIState>,
//     Option<Name>
// ));



// #[derive(Debug)]
pub struct World {
    ids: usize,
    pub entity_grid: Vec<Vec<Box<dyn Any>>>

}

pub trait IntoComponents {
    fn into_component_vec(self) -> Vec<Box<dyn Any>>;
}

macro_rules! impl_into_components {
    ($($T:ident),*) => {
        impl<$($T,)*> IntoComponents for ($($T,)*)
        where
            $($T: Any + 'static,)*
        {
            fn into_component_vec(self) -> Vec<Box<dyn Any>> {
                let ($($T,)*) = self;
                vec![
                    $(Box::new($T),)*
                ]
            }

        }
    };
}

impl_into_components!(T1);
impl_into_components!(T1, T2);
impl_into_components!(T1, T2, T3);
impl_into_components!(T1, T2, T3, T4);

impl World {
    pub fn new() -> Self {
        World {
            ids: 0,
            entity_grid: Vec::new(),
        }
    }

    pub fn insert<T: IntoComponents>(&mut self, components: T) {
        let component_vec = components.into_component_vec();
        self.entity_grid.push(component_vec);
        self.ids += 1;
    }
}





