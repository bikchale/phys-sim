use rand::RngExt;
use raylib::prelude::*;
use std::collections::HashMap;
use slotmap;

use crate::engine::ElementType::{DynamicSolid, StaticSolid};

// new keys
slotmap::new_key_type! {
  pub struct dot_key;
}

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
  pub pos: slotmap::SlotMap<dot_key, Vector2>,
  pub prev_pos: slotmap::SecondaryMap<dot_key, Vector2>,
  pub kind: slotmap::SecondaryMap<dot_key, ElementType>,
  pub inv_mass: slotmap::SecondaryMap<dot_key, f32>,
  pub temperature: slotmap::SecondaryMap<dot_key, f32>,

  // bonds
  pub a: Vec<dot_key>,
  pub b: Vec<dot_key>,
  pub rest_length: Vec<f32>,
  pub stiffness: Vec<f32>,

  // map (keyed by cell coordinates of size bond_diameter)
  pub map: HashMap<(i32, i32), Vec<dot_key>>,
  pub bond_radius: f32,
  pub bond_diameter: f32,
  pub inv_bond_diameter: f32,
}

impl World {
  pub fn new(rad: u32) -> World {
    let radius = rad as f32;
    let diameter = radius * 2.0;
    World {
      pos: slotmap::SlotMap::with_key(),
      prev_pos: slotmap::SecondaryMap::new(),
      kind: slotmap::SecondaryMap::new(),
      inv_mass: slotmap::SecondaryMap::new(),
      temperature: slotmap::SecondaryMap::new(),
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
    for (k, v) in &self.pos {
      let cell = self.cell_coords(*v);
      self.map.entry(cell).or_default().push(k);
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
    let is_dynamic = element == ElementType::DynamicSolid;

    // push new dot
    let key = self.pos.insert(pos);
    self.prev_pos.insert(key, pos);
    self.inv_mass.insert(key, if element == ElementType::StaticSolid {
      0.0
    } else {
      1.0
    });
    self.kind.insert(key, element);
    self.temperature.insert(key, 22.0);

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
        self.add_bond(key, other_idx, 1.0);
      }
    }

    self.map.entry(cell).or_default().push(key);
  }

  pub fn remove_dot(&mut self, key: dot_key) {
    if let Some(pos) = self.pos.remove(key) {
      self.prev_pos.remove(key);
      self.kind.remove(key);
      self.inv_mass.remove(key);
      self.temperature.remove(key);

      let cell = self.cell_coords(pos);
      if let Some(cell_dots) = self.map.get_mut(&cell) {
        cell_dots.retain(|&k| k != key);
      }

      for i in (0..self.a.len()).rev() {
        if self.a[i] == key || self.b[i] == key {
          self.a.swap_remove(i);
          self.b.swap_remove(i);
          self.rest_length.swap_remove(i);
          self.stiffness.swap_remove(i);
        }
      }
    }
  }

  pub fn remove_bonds(&mut self) {
    for idx in 0..self.a.len() {
      if !self.pos.contains_key(self.a[idx]) { // if ts key doesn't exist, remove it
        self.a.swap_remove(idx);
        self.b.swap_remove(idx);
        self.rest_length.swap_remove(idx);
        self.stiffness.swap_remove(idx);
      }
    }
    for idx in 0..self.b.len() {
      if !self.pos.contains_key(self.b[idx]) { // if ts key doesn't exist, remove it
        self.a.swap_remove(idx);
        self.b.swap_remove(idx);
        self.rest_length.swap_remove(idx);
        self.stiffness.swap_remove(idx);
      }
    }
  }

  pub fn physics(&mut self, substeps: u32, gravity: f32) {
    let substeps_f = substeps as f32;
    let sub_gravity = gravity / (substeps_f * substeps_f);

    for _ in 0..substeps {
      // remove broken bonds
      self.remove_bonds();
      // mmm physics
      for &key in &self.pos.keys().collect::<Vec<_>>() {
        if self.kind[key] == ElementType::StaticSolid {
          continue;
        }
        let vel = (self.pos[key] - self.prev_pos[key]) * 0.99;
        self.prev_pos[key] = self.pos[key];
        // gas physics
        if self.kind[key] == ElementType::Gas {
          self.pos[key] += Vector2 {
            x: rand::random_range(-1.0..=1.0),
            y: rand::random_range(-1.0..=1.0) - 0.01, // moves upward randomly
          };
          continue;
        }
        // water physics
        if self.kind[key] == ElementType::Liquid {
          self.pos[key] += Vector2 {
            x: rand::random_range(-0.1..=0.1) / substeps_f,
            y: 0.0,
          }
        }
        self.pos[key] += vel
          + Vector2 {
            x: 0.0,
            y: sub_gravity,
          };
      }

      for _ in 0..16 * substeps {
        self.solve_bonds();
      }
      self.update_grid();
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

    for &key in &self.pos.keys().collect::<Vec<_>>() {
      let pos_a = self.pos[key];
      let (cx, cy) = self.cell_coords(pos_a);

      for dx in -1..=1 {
        for dy in -1..=1 {
          if let Some(indices) = self.map.get(&(cx + dx, cy + dy)) {
            for &other_idx in indices {
              if key >= other_idx {
                continue;
              }

              // get og vector &  dist
              let delta = self.pos[key] - self.pos[other_idx];
              let dist_sq = delta.x * delta.x + delta.y * delta.y;

              // check if too close && not the same
              if dist_sq < min_dist_sq && dist_sq > 0.0001 {
                let dist = dist_sq.sqrt();
                let overlap = min_dist - dist;
                let normal = delta / Vector2 { x: dist, y: dist }; // puush direction

                // push based on inv_mass
                let inv_mass_a = self.inv_mass[key];
                let inv_mass_b = self.inv_mass[other_idx];
                let total_inv_mass = inv_mass_a + inv_mass_b;

                if total_inv_mass > 0.0 {
                  let push = normal * (overlap / total_inv_mass);
                  self.pos[key] += push * inv_mass_a;
                  self.pos[other_idx] -= push * inv_mass_b;
                }
              }
            }
          }
        }
      }
    }
  }

  pub fn add_bond(&mut self, idx_a: dot_key, idx_b: dot_key, stiffness: f32) {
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
