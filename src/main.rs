use raylib::prelude::*;
mod engine;
use engine::*;

fn brush_kind_as_string(kind: &ElementType) -> &str {
  match kind {
    &ElementType::Gas => "Gas",
    &ElementType::StaticSolid => "StaticSolid",
    &ElementType::Powder => "Powder",
    &ElementType::Liquid => "Liquid",
    &ElementType::DynamicSolid => "DynamicSolid"
  }
}
fn main() {
  // --- CONSTANTS --- //
  const BOND_RADIUS: u32 = 4;
  const SUBSTEPS: u32    = 8;
  const GRAVITY: f32     = 0.35;
  const FRAMERATE: u32   = 60;

  let mut world = World::new(BOND_RADIUS);
  let mut brush_kind = ElementType::StaticSolid;
  let mut brush_radius: f32 = 16.0; // starting brush size
  let mut paused = false;
  let mut show_bonds = false;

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
    if d.is_key_pressed(KeyboardKey::KEY_B) {show_bonds = !show_bonds; }

    // change element types for brush
    if d.is_key_pressed(KeyboardKey::KEY_A) { brush_kind = ElementType::StaticSolid; }
    if d.is_key_pressed(KeyboardKey::KEY_S) { brush_kind = ElementType::DynamicSolid; }
    if d.is_key_pressed(KeyboardKey::KEY_D) { brush_kind = ElementType::Powder; }
    if d.is_key_pressed(KeyboardKey::KEY_F) { brush_kind = ElementType::Liquid; }
    if d.is_key_pressed(KeyboardKey::KEY_G) { brush_kind = ElementType::Gas; }

    // resize brush with scroll wheel
    let wheel = d.get_mouse_wheel_move();
    if wheel != 0.0 {
      brush_radius = (brush_radius + wheel * 4.0).clamp(world.bond_radius, 120.0);
    }

    // draw new dots in a circle
    let mouse_pos = d.get_mouse_position();
    if d.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT) {
      let step = world.bond_diameter as i32;
      let r = brush_radius as i32;

      for dy in (-r..=r).step_by(step as usize) {
        for dx in (-r..=r).step_by(step as usize) {
          if dx * dx + dy * dy <= r * r {
            let spawn_pos = Vector2 {
              x: mouse_pos.x + dx as f32,
              y: mouse_pos.y + dy as f32,
            };
            if world.is_clear_to_spawn(spawn_pos) {
              world.add_dot(spawn_pos, brush_kind.clone());
            }
          }
        }
      }
    } else if d.is_mouse_button_down(MouseButton::MOUSE_BUTTON_RIGHT) {
      let step = world.bond_diameter as i32;
      let r = brush_radius as i32;

      for dy in (-r..=r).step_by(step as usize) {
        for dx in (-r..=r).step_by(step as usize) {
          if dx * dx + dy * dy <= r * r {
            let erase_pos = Vector2 {
              x: mouse_pos.x + dx as f32,
              y: mouse_pos.y + dy as f32,
            };
            let cell = world.cell_coords(erase_pos);
            if let Some(keys) = world.map.remove(&cell) {
              for key in keys {
                world.remove_dot(key);
              }
            }
          }
        }
      }
    }

    // physics
    if !paused {
      world.update_grid();
      world.physics(SUBSTEPS, GRAVITY);
    }

    // render particles
    for (key, value) in &world.pos {
      d.draw_circle(
        value.x as i32,
        value.y as i32,
        world.bond_radius,
        get_colour(&world.kind[key]),
      );
    }

    // render bonds
    if show_bonds {
      for idx in 0..world.a.len() {
        d.draw_line(
          world.pos[world.a[idx]].x as i32, 
          world.pos[world.a[idx]].y as i32, 
          world.pos[world.b[idx]].x as i32, 
          world.pos[world.b[idx]].y as i32, 
          Color::LIME
        );
      }
    }

    // draw brush outline so you can see its size
    d.draw_circle_lines(
      mouse_pos.x as i32,
      mouse_pos.y as i32,
      brush_radius,
      Color::WHITE,
    );

    // draw ui
    d.draw_text(&format!("Paused: {} | Tool: {} | Show bonds: {}", 
        paused, 
        brush_kind_as_string(&brush_kind),
        show_bonds), 
      10, 10, 20, Color::WHITE);
  }
}

