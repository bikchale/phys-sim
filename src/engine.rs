use rand::RngExt;
use raylib::prelude::*;
use std::collections::HashMap;

use crate::engine::ElementType::{DynamicSolid, StaticSolid};

#[derive(PartialEq, Clone)]
pub enum ElementType {
  DynamicSolid,
  StaticSolid,
  Powder,
  Liquid,
  Gas,
}

pub fn get_colour(elem: &ElementType) -> Color {
  match elem {
    ElementType::DynamicSolid => return Color::WHITE,
    ElementType::StaticSolid => return Color::GRAY,
    ElementType::Powder => return Color::YELLOW,
    ElementType::Liquid => return Color::BLUE,
    ElementType::Gas => return Color::LIGHTGRAY,
  };
}

pub struct World {
  // dots
  pub pos: Vec<Vector2>,
  pub prev_pos: Vec<Vector2>,
  pub kind: Vec<ElementType>,
  pub inv_mass: Vec<f32>,

  // bonds
  pub a: Vec<usize>,
  pub b: Vec<usize>,
  pub rest_length: Vec<f32>,
  pub stiffness: Vec<f32>,

  // map (keyed by cell coordinates of size bond_diameter)
  pub map: HashMap<(i32, i32), Vec<usize>>,
  pub bond_radius: f32,
  pub bond_diameter: f32,
  pub inv_bond_diameter: f32,
}

impl World {
  pub fn new(rad: u32) -> World {
    let radius = rad as f32;
    let diameter = radius * 2.0;
    World {
      pos: Vec::new(),
      prev_pos: Vec::new(),
      kind: Vec::new(),
      inv_mass: Vec::new(),
      a: Vec::new(),
      b: Vec::new(),
      rest_length: Vec::new(),
      stiffness: Vec::new(),
      map: HashMap::new(),
      bond_radius: radius,
      bond_diameter: diameter,
      inv_bond_diameter: 1.0 / diameter,
    }
  }

  pub fn cell_coords(&self, pos: Vector2) -> (i32, i32) {
    (
      (pos.x * self.inv_bond_diameter).floor() as i32,
      (pos.y * self.inv_bond_diameter).floor() as i32,
    )
  }

  pub fn update_grid(&mut self) {
    self.map.clear();
    for i in 0..self.pos.len() {
      let cell = self.cell_coords(self.pos[i]);
      self.map.entry(cell).or_default().push(i);
    }
  }

  pub fn is_clear_to_spawn(&self, candidate: Vector2) -> bool {
    let (cx, cy) = self.cell_coords(candidate);
    let min_dist_sq = self.bond_diameter * self.bond_diameter;

    // Check the 3x3 neighborhood of cells around the candidate
    for dx in -1..=1 {
      for dy in -1..=1 {
        if let Some(indices) = self.map.get(&(cx + dx, cy + dy)) {
          for &idx in indices {
            let other = self.pos[idx];
            let dist_sq = (candidate.x - other.x).powi(2) + (candidate.y - other.y).powi(2);
            if dist_sq < min_dist_sq {
              return false;
            }
          }
        }
      }
    }
    true
  }

  pub fn add_dot(&mut self, pos: Vector2, element: ElementType) {
    let idx = self.pos.len();
    self.pos.push(pos);
    self.prev_pos.push(pos);
    if matches!(&element, ElementType::StaticSolid) {
      self.inv_mass.push(0.0); // immovable
    } else {
      self.inv_mass.push(1.0); // default mass
    }
    self.kind.push(element);
    let cell = self.cell_coords(pos);
    self.map.entry(cell).or_default().push(idx);
  }

  pub fn physics(&mut self, substeps: u32, gravity: f32) {
    let substeps_f = substeps as f32;
    let sub_gravity = gravity / (substeps_f * substeps_f);

    for _ in 0..substeps {
      // mmm physics
      for idx in 0..self.pos.len() {
        if self.kind[idx] == ElementType::StaticSolid {
          continue;
        }
        let vel = self.pos[idx] - self.prev_pos[idx];
        self.prev_pos[idx] = self.pos[idx];
        // gas physics
        if self.kind[idx] == ElementType::Gas {
          self.pos[idx] += Vector2 {
            x: rand::random_range(-1.0..=1.0),
            y: rand::random_range(-1.0..=1.0) - 0.01, // moves upward randomly
          };
          continue;
        }
        // water physics
        if self.kind[idx] == ElementType::Liquid {
          self.pos[idx] += Vector2 {
            x: rand::random_range(-0.1..=0.1),
            y: 0.0,
          }
        }
        self.pos[idx] += vel
          + Vector2 {
            x: 0.0,
            y: sub_gravity,
          };
      }

      // self.solve_bonds();
      // self.update_grid();
      self.solve_collisions();
      // self.constrain_to_bounds();
    }
  }

  // other physics functions
  //  fn solve_bonds(&mut self) {
  //
  //  }
  pub fn solve_collisions(&mut self) {
    let min_dist = self.bond_diameter;
    let min_dist_sq = min_dist * min_dist;

    for idx in 0..self.pos.len() {
      let pos_a = self.pos[idx];
      let (cx, cy) = self.cell_coords(pos_a);

      for dx in -1..=1 {
        for dy in -1..=1 {
          if let Some(indices) = self.map.get(&(cx + dx, cy + dy)) {
            for &other_idx in indices {
              if idx >= other_idx {
                continue;
              }

              // get og vector &  dist
              let delta = self.pos[idx] - self.pos[other_idx];
              let dist_sq = delta.x * delta.x + delta.y * delta.y;

              // check if too close && not the same
              if dist_sq < min_dist_sq && dist_sq > 0.0001 {
                let dist = dist_sq.sqrt();
                let overlap = min_dist - dist;
                let normal = delta / Vector2 { x: dist, y: dist }; // puush direction

                // push based on inv_mass
                let inv_mass_a = self.inv_mass[idx];
                let inv_mass_b = self.inv_mass[other_idx];
                let total_inv_mass = inv_mass_a + inv_mass_b;

                if total_inv_mass > 0.0 {
                  let push = normal * (overlap / total_inv_mass);
                  self.pos[idx] += push * inv_mass_a;
                  self.pos[other_idx] -= push * inv_mass_b;
                }
              }
            }
          }
        }
      }
    }
  }
}
