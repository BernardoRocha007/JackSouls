use nalgebra::{Isometry3, Point3, Vector3};
use rapier3d::control::{CharacterAutostep, CharacterLength, KinematicCharacterController};
use rapier3d::prelude::*;

use crate::data::{game_data, ArenaSpec};

pub struct ArenaPhysics {
    pub collider_set: ColliderSet,
    pub rigid_body_set: RigidBodySet,
    pub query_pipeline: QueryPipeline,
    pub controller: KinematicCharacterController,
}

impl ArenaPhysics {
    /// Constrói o mundo de colisão determinístico para a arena "Ruínas da Fenda"
    /// diretamente a partir de `data/arenas.json`.
    pub fn new_ruinas_da_fenda() -> Self {
        Self::from_spec(&game_data().arena)
    }

    pub fn from_spec(spec: &ArenaSpec) -> Self {
        let mut collider_set = ColliderSet::new();
        let rigid_body_set = RigidBodySet::new();

        // Plataformas (cuboides estáticos pareados com data/arenas.json)
        for p in &spec.platforms {
            let col = ColliderBuilder::cuboid(p.size[0] * 0.5, p.size[1] * 0.5, p.size[2] * 0.5)
                .translation(vector![p.pos[0], p.pos[1], p.pos[2]])
                .build();
            collider_set.insert(col);
        }

        // Rampas (TriMesh/cunhas suaves — inclusive onde o visual tem degraus)
        for r in &spec.ramps {
            if let Some(ramp_col) = build_ramp_trimesh(r.start, r.end, r.width) {
                collider_set.insert(ramp_col);
            }
        }

        // Pilares cilíndricos
        for pil in &spec.pillars {
            let col = ColliderBuilder::cylinder(pil.height * 0.5, pil.radius)
                .translation(vector![
                    pil.pos[0],
                    pil.pos[1] + pil.height * 0.5,
                    pil.pos[2]
                ])
                .build();
            collider_set.insert(col);
        }

        // Muretas baixas de cobertura tática
        for w in &spec.low_walls {
            let iso = Isometry3::new(
                vector![w.pos[0], w.pos[1], w.pos[2]],
                vector![0.0, w.yaw, 0.0],
            );
            let col = ColliderBuilder::cuboid(w.size[0] * 0.5, w.size[1] * 0.5, w.size[2] * 0.5)
                .position(iso)
                .build();
            collider_set.insert(col);
        }

        // Muralha perimetral (impede fuga da arena)
        let wall_count = spec.wall_segments.max(8);
        let seg_half_width =
            (std::f32::consts::PI / wall_count as f32).tan() * spec.wall_radius + 0.5;
        let wall_half_h = spec.wall_base_height.max(4.0);
        for i in 0..wall_count {
            let angle = (i as f32 / wall_count as f32) * std::f32::consts::TAU;
            let iso = Isometry3::new(
                vector![
                    angle.sin() * spec.wall_radius,
                    wall_half_h,
                    angle.cos() * spec.wall_radius
                ],
                vector![0.0, angle, 0.0],
            );
            let col = ColliderBuilder::cuboid(
                seg_half_width,
                wall_half_h,
                spec.wall_thickness * 0.5,
            )
            .position(iso)
            .build();
            collider_set.insert(col);
        }

        let mut query_pipeline = QueryPipeline::new();
        query_pipeline.update(&collider_set);

        let mut controller = KinematicCharacterController::default();
        controller.offset = CharacterLength::Absolute(0.02);
        controller.slide = true;
        controller.autostep = Some(CharacterAutostep {
            max_height: CharacterLength::Absolute(0.55),
            min_width: CharacterLength::Absolute(0.08),
            include_dynamic_bodies: false,
        });
        controller.max_slope_climb_angle = 50.0_f32.to_radians();
        controller.min_slope_slide_angle = 55.0_f32.to_radians();
        controller.snap_to_ground = Some(CharacterLength::Absolute(0.45));

        Self {
            collider_set,
            rigid_body_set,
            query_pipeline,
            controller,
        }
    }

    /// Move uma cápsula de lutador aplicando colisão em rampas, degraus e paredes.
    /// Retorna `(nova_pos_x, nova_pos_y, nova_pos_z, grounded)`.
    pub fn move_fighter(
        &self,
        x: f32,
        y: f32,
        z: f32,
        desired_dx: f32,
        desired_dy: f32,
        desired_dz: f32,
        dt: f32,
    ) -> (f32, f32, f32, bool) {
        let capsule = Capsule::new_y(0.55, 0.42);
        let center_y = y + 0.97;
        let pos = Isometry3::translation(x, center_y, z);
        let result = self.controller.move_shape(
            dt,
            &self.rigid_body_set,
            &self.collider_set,
            &self.query_pipeline,
            &capsule,
            &pos,
            Vector3::new(desired_dx, desired_dy, desired_dz),
            QueryFilter::default(),
            |_| {},
        );
        let nx = x + result.translation.x;
        let ny = y + result.translation.y;
        let nz = z + result.translation.z;
        (nx, ny, nz, result.grounded)
    }
}

fn build_ramp_trimesh(start: [f32; 3], end: [f32; 3], width: f32) -> Option<Collider> {
    let dir_x = end[0] - start[0];
    let dir_z = end[2] - start[2];
    let len = (dir_x * dir_x + dir_z * dir_z).sqrt();
    if len < 1e-4 {
        return None;
    }
    let px = -dir_z / len * (width * 0.5);
    let pz = dir_x / len * (width * 0.5);

    // Rebaixa levemente a base de entrada da rampa (-0.05) para eliminar micro-degrau na junção com o piso
    let start_y = start[1] - 0.05;
    let p0 = Point3::new(start[0] - px, start_y, start[2] - pz);
    let p1 = Point3::new(start[0] + px, start_y, start[2] + pz);
    let p2 = Point3::new(end[0] + px, end[1], end[2] + pz);
    let p3 = Point3::new(end[0] - px, end[1], end[2] - pz);
    let p4 = Point3::new(end[0] + px, start_y, end[2] + pz);
    let p5 = Point3::new(end[0] - px, start_y, end[2] - pz);

    let vertices = vec![p0, p1, p2, p3, p4, p5];
    let indices = vec![
        [0, 1, 2],
        [0, 2, 3], // Superfície inclinada
        [1, 4, 2], // Lateral direita
        [0, 3, 5], // Lateral esquerda
        [2, 4, 5],
        [2, 5, 3], // Parede traseira
    ];
    Some(ColliderBuilder::trimesh(vertices, indices).build())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::FIXED_DT;

    #[test]
    fn climbs_north_steep_ramp_to_sanctuary_top() {
        let phys = ArenaPhysics::new_ruinas_da_fenda();
        let (mut x, mut y, mut z) = (-5.5_f32, 0.0_f32, -9.0_f32);
        let mut grounded = true;
        for _ in 0..180 {
            let dy = if grounded {
                -1.5 * FIXED_DT
            } else {
                -10.0 * FIXED_DT
            };
            (x, y, z, grounded) =
                phys.move_fighter(x, y, z, 0.0, dy, -5.4 * FIXED_DT, FIXED_DT);
        }
        assert!(
            y > 3.3,
            "expected fighter at sanctuary elevation 3.4, got y={y}"
        );
        assert!(grounded);
    }

    #[test]
    fn stepping_off_north_ledge_triggers_freefall_then_lands() {
        let phys = ArenaPhysics::new_ruinas_da_fenda();
        let (x, mut y, mut z) = (0.0_f32, 3.4_f32, -14.2_f32);
        let mut grounded;
        let mut saw_airborne = false;
        let mut vy = 0.0_f32;
        for _ in 0..120 {
            let (_, ny, nz, g) =
                phys.move_fighter(x, y, z, 0.0, vy * FIXED_DT, 4.0 * FIXED_DT, FIXED_DT);
            if !g {
                saw_airborne = true;
                vy = (vy - 22.0 * FIXED_DT).max(-28.0);
            } else {
                vy = -1.5;
            }
            y = ny;
            z = nz;
            grounded = g;
            if saw_airborne && grounded && y < 0.5 {
                break;
            }
        }
        assert!(
            saw_airborne,
            "fighter must become airborne when dropping off ledge"
        );
        assert!(y < 0.5, "fighter must land on central courtyard, got y={y}");
    }

    #[test]
    fn perimeter_wall_blocks_escaping_arena() {
        let phys = ArenaPhysics::new_ruinas_da_fenda();
        let (mut x, mut y, mut z) = (24.0_f32, 0.0_f32, 0.0_f32);
        for _ in 0..120 {
            (x, y, z, _) =
                phys.move_fighter(x, y, z, 8.0 * FIXED_DT, -1.5 * FIXED_DT, 0.0, FIXED_DT);
        }
        let dist = (x * x + z * z).sqrt();
        assert!(dist < 27.5, "fighter escaped perimeter wall: dist={dist}");
    }
}
