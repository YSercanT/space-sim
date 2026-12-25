use macroquad::prelude::*;

pub const VERTEX: &str = r#"
    #version 100

    attribute vec3 position;
    attribute vec2 texcoord;

    uniform mat4 Model;
    uniform mat4 Projection;

    varying vec2 uv;

    void main() {
        gl_Position = Projection * Model * vec4(position, 1.0);
        uv = texcoord;
    }
"#;

pub const FRAGMENT: &str = r#"
    #version 100
    precision mediump float;

    varying vec2 uv;
    uniform sampler2D Texture;
    uniform float donus_acisi;

    void main() {
        vec2 uv_donuk = vec2(fract(uv.x + donus_acisi / 6.2831), uv.y);
        gl_FragColor = texture2D(Texture, uv_donuk);
    }
"#;

pub fn materyal_olustur() -> Material {
    load_material(
        ShaderSource::Glsl {
            vertex: VERTEX,
            fragment: FRAGMENT,
        },
        MaterialParams {
            uniforms: vec![UniformDesc::new("donus_acisi", UniformType::Float1)],
            textures: vec![],
            // Derinlik tamponuna yaz: halka ve izler gezegenin önünde/arkasında doğru görünsün
            pipeline_params: PipelineParams {
                depth_write: true,
                depth_test: Comparison::LessOrEqual,
                ..Default::default()
            },
        },
    )
    .unwrap()
}
