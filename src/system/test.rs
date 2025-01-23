use super::components::{Position, World};

#[test]
fn test_world() {
    let mut world = World::new();

    let test_object = (
        "testman",
        Position{x: 0.1, y: 0.1}
    );

    world.insert((
        "test_object", 
        Position{x: 1.0, y: 1.0}
    ));

    print!("grid: {:?}", world.entity_grid);

    world.insert(test_object);

    print!("grid: {:?}", world.entity_grid);
}