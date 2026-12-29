use nalgebra::{Isometry3, Point3, Vector3};
use rapier3d::control::{CharacterAutostep, CharacterLength, KinematicCharacterController};
use rapier3d::prelude::*;

pub struct ArenaPhysics {
    pub collider_set: ColliderSet,
    pub rigid_body_set: RigidBodySet,
    pub query_pipeline: QueryPipeline,
    pub controller: KinematicCharacterController,
}

impl ArenaPhysics {
    /// Constrói o mundo de colisão determinístico para a arena "Ruínas da Fenda"
    /// (pátio plano, plataformas elevadas, rampas íngremes/suaves e pilares).
    pub fn new_ruinas_da_fenda() -> Self {
        let mut collider_set = ColliderSet::new();
        let rigid_body_set = RigidBodySet::new();

        // Plataformas (cuboides estáticos pareados com data/arenas.json)
        let platforms: [([f32; 3], [f32; 3]); 6] = [
            ([0.0, -0.5, 0.0], [29.0, 0.5, 29.0]),     // Pátio central
            ([0.0, 1.7, -18.5], [9.0, 1.7, 4.5]),      // Santuário Norte (y=3.4)
            ([0.0, 1.1, 18.5], [8.0, 1.1, 4.0]),       // Terraço Sul (y=2.2)
            ([18.5, 1.25, 0.0], [4.0, 1.25, 7.0]),     // Mirante Leste (y=2.5)
            ([-18.5, 0.85, 0.0], [4.0, 0.85, 7.0]),    // Ruína Oeste (y=1.7)
            ([0.0, 0.22, 0.0], [4.25, 0.22, 4.25]),    // Estágio Central (degrau)
        ];
        for (pos, half) in platforms {
            let col = ColliderBuilder::cuboid(half[0], half[1], half[2])
                .translation(vector![pos[0], pos[1], pos[2]])
                .build();
            collider_set.insert(col);
        }

        // Rampas (TriMesh/cunhas suaves — inclusive onde o visual tem degraus)
        let ramps: [([f32; 3], [f32; 3], f32); 5] = [
            ([-5.5, 0.0, -9.5], [-5.5, 3.4, -14.2], 4.2),
            ([5.5, 0.0, -9.5], [5.5, 3.4, -14.2], 4.2),
            ([0.0, 0.0, 10.2], [0.0, 2.2, 14.5], 5.4),
            ([9.8, 0.0, 0.0], [14.5, 2.5, 0.0], 4.6),
            ([-10.0, 0.0, 0.0], [-14.5, 1.7, 0.0], 4.8),
        ];
        for (start, end, width) in ramps {
            if let Some(ramp_col) = build_ramp_trimesh(start, end, width) {
                collider_set.insert(ramp_col);
            }
        }

        // Pilares cilíndricos
        let pillars: [([f32; 3], f32, f32); 6] = [
            ([-8.5, 0.0, -8.5], 1.1, 6.4),
            ([8.5, 0.0, -8.5], 1.1, 5.1),
            ([-8.5, 0.0, 8.5], 1.1, 4.2),
            ([8.5, 0.0, 8.5], 1.1, 6.8),
            ([-7.2, 3.4, -18.5], 0.9, 4.6),
            ([7.2, 3.4, -18.5], 0.9, 3.8),
        ];
        for (base, radius, height) in pillars {
            let col = ColliderBuilder::cylinder(height * 0.5, radius)
                .translation(vector![base[0], base[1] + height * 0.5, base[2]])
                .build();
            collider_set.insert(col);
        }

        let mut query_pipeline = QueryPipeline::new();
        query_pipeline.update(&collider_set);

        let mut controller = KinematicCharacterController::default();
        controller.autostep = Some(CharacterAutostep {
            max_height: CharacterLength::Absolute(0.5),
            min_width: CharacterLength::Absolute(0.25),
            include_dynamic_bodies: false,
        });
        controller.max_slope_climb_angle = 48.0_f32.to_radians();
        controller.min_slope_slide_angle = 52.0_f32.to_radians();
        controller.snap_to_ground = Some(CharacterLength::Absolute(0.35));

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

    let p0 = Point3::new(start[0] - px, start[1], start[2] - pz);
    let p1 = Point3::new(start[0] + px, start[1], start[2] + pz);
    let p2 = Point3::new(end[0] + px, end[1], end[2] + pz);
    let p3 = Point3::new(end[0] - px, end[1], end[2] - pz);
    let p4 = Point3::new(end[0] + px, start[1], end[2] + pz);
    let p5 = Point3::new(end[0] - px, start[1], end[2] - pz);

    let vertices = vec![p0, p1, p2, p3, p4, p5];
    let indices = vec![
        [0, 1, 2],
        [0, 2, 3], // Superfície inclinada
        [1, 4, 2], // Lateral direita
        [0, 3, 5], // Lateral esquerda
        [2, 4, 5],
        [2, 5, 3], // Parede traseira
    ];
    Some(ColliderBuilder::trimesh(vertices, indices).ok()?.build())
}
