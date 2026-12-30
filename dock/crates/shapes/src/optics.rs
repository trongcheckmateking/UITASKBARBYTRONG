// Lưu Ly Desktop 3.5.0 · modified 2026-12-30. See LUULY.md.
//! Local affine lens at an edge. The outer boundary samples further inside
//! the panel. Displacement reaches zero at the inner boundary. Masking the
//! result with a smooth falloff softens the derivative at that join.
#[derive(Clone, Copy, Debug)]
pub struct Band {
    pub width: f32,
    pub across_x: bool,
    pub far: bool,
    pub matrix: [f32; 6],
}

pub fn bands(scale: f32, depth: f32) -> [Band; 4] {
    let width = (22.0 * scale.clamp(0.5, 4.0)).round();
    let shift = width * depth.clamp(0., 0.68);
    let zoom = width / (width - shift);
    std::array::from_fn(|i| {
        let across_x = i < 2;
        let far = i % 2 == 1;
        let delta = if far { 0. } else { -zoom * shift };
        let matrix = if across_x { [zoom,0.,0.,1.,delta,0.] } else { [1.,0.,0.,zoom,0.,delta] };
        Band { width, across_x, far, matrix }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_edges_join_the_undistorted_center_and_sample_inwards() {
        for scale in [0.5, 1., 1.25, 1.5, 1.75, 2., 3., 4.] {
            for depth in [0., 0.31, 0.57, 0.68] {
                for b in bands(scale, depth) {
                    let [xx,_,_,yy,tx,ty]=b.matrix;
                    let sample=|x:f32| if b.across_x {(x-tx)/xx} else {(x-ty)/yy};
                    let (outer,inner)=if b.far {(b.width,0.)}else{(0.,b.width)};
                    assert!((sample(inner)-inner).abs()<0.001);
                    assert!((sample(outer)-outer-(inner-outer)*depth).abs()<0.001);
                    for i in 0..=100 {
                        let x=sample(i as f32*b.width/100.);
                        assert!(x>=-0.001 && x<=b.width+0.001);
                    }
                }
            }
        }
    }

    #[test]
    fn opposite_edges_agree_under_mirroring_and_dont_warp_text_axis() {
        let [left,right,top,bottom]=bands(1.25,0.57);
        for (a,b) in [(left,right),(top,bottom)] {
            let (i,j)=if a.across_x {(0,4)}else{(3,5)};
            assert_eq!(a.matrix[3-i],1.);
            assert_eq!(a.matrix[9-j],0.);
            for x in 0..=a.width as i32 {
                let u=(x as f32-a.matrix[j])/a.matrix[i];
                let v=(a.width-x as f32-b.matrix[j])/b.matrix[i];
                assert!((u+v-a.width).abs()<0.001);
            }
        }
    }
}
