//! R-0024 AC4: a crate outside motoreel's repository that takes
//! motoreel-humano by git rev draws a frame of the figure. CI copies this
//! file out of the checkout and writes its manifest (`checks.yml`).
use garust::Motor3;
use motoreel::{Camera, Faceted, FrameSink, Layer, Light, Look, Material, PpmSink, Rgb, Scene};
use motoreel_humano::{figura_en, Ajuste, Angulos, Base, Capas, Carne, Manos, Ropa};

fn tono(r: u8, g: u8, b: u8, layer: Layer) -> Material {
    Material::new(&[Rgb { r, g, b }]).expect("one tone").with_layer(layer)
}

fn main() {
    let ropa = Ropa {
        piel: tono(100, 150, 200, Layer::Skin),
        short: tono(40, 50, 90, Layer::Skin),
        tenis: tono(230, 230, 230, Layer::Skin),
        tinta: tono(10, 10, 20, Layer::Skin),
        hueso_rayos: tono(220, 240, 250, Layer::Inner),
    };
    let carne = Carne {
        musculo: tono(190, 80, 80, Layer::Skin),
        sombra: tono(120, 40, 50, Layer::Skin),
        carga: tono(250, 140, 30, Layer::Skin),
        hueso: tono(160, 170, 200, Layer::Skin),
        neutro: tono(150, 155, 170, Layer::Skin),
    };
    let pose = Angulos::new(
        Ajuste::new(Base::del_cuerpo(), None, None),
        &[],
        Motor3::identity(),
        Manos::Abiertas,
        None,
    )
    .expect("the rest pose");
    let mut scene = Scene::new(1.0);
    scene.camera = Camera::orthographic(
        Motor3::translator(0.0, 0.95, 0.0).compose(&Motor3::translator(0.0, 0.0, 5.0)),
    );
    let objetos = figura_en(&ropa, &carne, &pose, Capas::MUSCULO, Vec::new()).expect("draws");
    let n = objetos.len();
    for o in objetos {
        scene.add(o);
    }
    let dir = std::env::args().nth(1).expect("an output directory");
    let mut sink = PpmSink::with_view(&dir, (90, 180), (1.2, 2.4)).expect("sink");
    let faceted = Faceted::new(3, 0.004).expect("valid");
    let look = Look {
        finish: &faceted,
        light: Light::new([-0.6, 0.6, 0.52]).expect("light"),
        seed: 3,
    };
    sink.frame(0, &scene.eval_with(0.0, &look)).expect("frame");
    println!("{n} objects drawn into {dir}/frame_00000.ppm");
}
