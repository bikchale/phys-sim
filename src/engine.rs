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
  pub temperature: Vec<f32>,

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
      temperature: Vec::new(),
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
    let is_dynamic = element == ElementType::DynamicSolid;

    // push new dot
    self.pos.push(pos);
    self.prev_pos.push(pos);
    self.inv_mass.push(if element == ElementType::StaticSolid {
      0.0
    } else {
      1.0
    });
    self.kind.push(element);
    self.temperature.push(22.0);

    let cell = self.cell_coords(pos);

    if is_dynamic {
      let max_bond_dist = self.bond_diameter * 2.5;
      let mut neighbors = Vec::new(); // temporary list

      for dx in -1..=1 {
        for dy in -1..=1 {
          if let Some(indices) = self.map.get(&(cell.0 + dx, cell.1 + dy)) {
            for &other_idx in indices {
              if matches!(
                self.kind[other_idx],
                ElementType::DynamicSolid | ElementType::StaticSolid
              ) {
                let dist = (pos - self.pos[other_idx]).length();
                if dist <= max_bond_dist {
                  neighbors.push(other_idx);
                }
              }
            }
          }
        }
      }

      for other_idx in neighbors {
        self.add_bond(idx, other_idx, 1.0);
      }
    }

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
        let vel = (self.pos[idx] - self.prev_pos[idx]) * 0.99;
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
            x: rand::random_range(-0.1..=0.1) / substeps_f,
            y: 0.0,
          }
        }
        self.pos[idx] += vel
          + Vector2 {
            x: 0.0,
            y: sub_gravity,
          };
      }

      for _ in 0..16 * substeps {
        self.solve_bonds();
      }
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

  pub fn add_bond(&mut self, idx_a: usize, idx_b: usize, stiffness: f32) {
    let dist = (self.pos[idx_a] - self.pos[idx_b]).length();
    self.a.push(idx_a);
    self.b.push(idx_b);
    self.rest_length.push(dist);
    self.stiffness.push(stiffness);
  }

  fn solve_bonds(&mut self) {
    for i in 0..self.a.len() {
      let idx_a = self.a[i];
      let idx_b = self.b[i];

      let delta = self.pos[idx_b] - self.pos[idx_a];
      let dist = delta.length();
      if dist < 0.0001 {
        continue;
      } // avoid divide-by-zero

      // dist diff
      let diff = (dist - self.rest_length[i]) / dist;

      // cange movement based on inv_mass
      let inv_mass_a = self.inv_mass[idx_a];
      let inv_mass_b = self.inv_mass[idx_b];
      let total_inv_mass = inv_mass_a + inv_mass_b;

      if total_inv_mass > 0.0 {
        let correction = delta * diff * self.stiffness[i] / Vector2 {
          x: total_inv_mass,
          y: total_inv_mass
        };
        self.pos[idx_a] += correction * inv_mass_a;
        self.pos[idx_b] -= correction * inv_mass_b;
      }
    }
  }
}
