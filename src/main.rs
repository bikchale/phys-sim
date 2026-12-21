use raylib::prelude::*;
mod engine;
use engine::*;

fn main() {
  // --- CONSTANTS --- //
  const BOND_RADIUS: u32 = 4;
  const SUBSTEPS: u32    = 4;
  const GRAVITY: f32  = 0.35;
  const FRAMERATE: u32  = 60;


  let mut world = World::new(BOND_RADIUS);
  let mut brush_kind = ElementType::StaticSolid;
  let mut paused = false;

  let (mut rl, thread) = raylib::init()
    .size(640, 480)
    .title("Hello, World")
    .build();

  rl.set_target_fps(FRAMERATE);

  while !rl.window_should_close() {
    let mut d = rl.begin_drawing(&thread);
    d.clear_background(Color::BLACK);

    // check if pause button pressed
    if d.is_key_pressed(KeyboardKey::KEY_SPACE) { paused = !paused; }

    // change element types for brush
    if d.is_key_pressed(KeyboardKey::KEY_A) {
      brush_kind = ElementType::StaticSolid;
    }
    if d.is_key_pressed(KeyboardKey::KEY_S) {
      brush_kind = ElementType::DynamicSolid;
    }
    if d.is_key_pressed(KeyboardKey::KEY_D) {
      brush_kind = ElementType::Powder;
    }
    if d.is_key_pressed(KeyboardKey::KEY_F) {
      brush_kind = ElementType::Liquid;
    }
    if d.is_key_pressed(KeyboardKey::KEY_G) {
      brush_kind = ElementType::Gas;
    }


    // draw new dots
    let mouse_pos = d.get_mouse_position();
    if d.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT) && world.is_clear_to_spawn(mouse_pos) {
      world.add_dot(mouse_pos, brush_kind.clone());
    }

    // physics
    if !paused {
      world.update_grid();
      world.physics(SUBSTEPS, GRAVITY);
    }

    for (idx, dot) in world.pos.iter().enumerate() {
      d.draw_circle(
        dot.x as i32,
        dot.y as i32,
        world.bond_radius,
        get_colour(&world.kind[idx]),
      );
    }
  }
}
