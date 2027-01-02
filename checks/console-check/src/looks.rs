//! Models with one color and with several, in every look that changes how the graphics chip mixes colors. Between them stand images, and a shape between two poses.
use crate::{ARROW, BALL, BENT, STONE};
use porpoise::{morph::Morph, prelude::*};

pub struct Looks {
    bent: Morph,
}

impl Looks {
    pub fn new() -> Looks {
        let mut bent = Morph::new(&BENT);
        bent.pose(0.25);
        bent.pose(0.5);
        Looks { bent }
    }

    pub fn draw(&self) {
        camera(Camera::new(vec3(0, 0, 11), vec3(0, 0, 0)).light(vec3(2, 3, 4), WHITE, rgb(70, 70, 90)));
        for (row, model) in [STONE, BALL].into_iter().enumerate() {
            let looks = [
                model,
                model.tint(rgb(120, 220, 90)),
                model.highlight(WHITE.fade(0.5)),
                model.reflection(0.5),
                model.tint(rgb(250, 200, 60)).reflection(0.3),
                model.reflection_from_alpha(),
                model.tint(ORANGE).transparent(),
                model.fade(0.5),
            ];
            for (i, look) in looks.into_iter().enumerate() {
                let at = vec3((i % 4) as f32 * 2.3 - 4.6, 3.1 - (row * 2 + i / 4) as f32 * 2.0, 0);
                draw(look.scale(0.9), at);
                if i % 2 == 0 {
                    draw(ARROW.billboard(0.6), at + vec3(1.15, -0.3, 0.5)); // its matrix must not stay for the next model
                }
            }
        }
        draw(self.bent.model().tint(SKY), vec3(4.6, 0, 0));
        draw(ARROW.billboard(1.0), vec3(4.6, 2, 0));
        draw(ARROW.billboard(1.0), vec3(4.6, -3, 0));
    }
}
