use eframe::{
    egui, egui_glow,
    glow::{self, HasContext},
};
use std::sync::{Arc, Mutex};

/// The pass only sees the world canvas. Labels, tools and selection outlines are painted afterwards.
pub struct Sunlight {
    program: glow::Program,
    vao: glow::VertexArray,
    scene: glow::Texture,
    size: [i32; 2],
}

const VERTEX: &str = "
out vec2 uv;
void main() {
    uv = vec2((gl_VertexID == 1) ? 2.0 : 0.0, (gl_VertexID == 2) ? 2.0 : 0.0);
    gl_Position = vec4(uv * 2.0 - 1.0, 0.0, 1.0);
}";
const FRAGMENT: &str = "
uniform sampler2D scene;
in vec2 uv;
out vec4 color;
float luminance(vec3 c) { return dot(c, vec3(0.2126, 0.7152, 0.0722)); }
vec3 glowAt(vec2 p) {
    vec3 c = texture(scene, p).rgb;
    return c * smoothstep(0.72, 0.98, luminance(c));
}
void main() {
    vec3 c = texture(scene, uv).rgb;
    float l = luminance(c);
    float sun = smoothstep(0.18, 0.87, l);
    vec3 tint = mix(vec3(0.91, 0.96, 1.06), vec3(1.12, 1.053, 0.94), sun);
    vec3 lit = (mix(vec3(l), c, 1.075) - 0.42) * 1.055 + 0.42;
    vec2 d = vec2(3.0) / vec2(textureSize(scene, 0));
    vec3 glow = (glowAt(uv+d) + glowAt(uv-d) + glowAt(uv+vec2(d.x,-d.y)) + glowAt(uv+vec2(-d.x,d.y))) * 0.025;
    color = vec4(clamp(lit*tint + glow*(1.0-c), 0.0, 1.0), 1.0);
}";

impl Sunlight {
    pub fn new(gl: &glow::Context) -> Result<Arc<Mutex<Self>>, String> {
        let version = egui_glow::ShaderVersion::get(gl);
        if !version.is_new_shader_interface() {
            return Err("Grafikdrivrutinen saknar GLSL 1.40 eller ES 3.0.".into());
        }
        let header = if version.is_embedded() {
            "#version 300 es\nprecision highp float;\n"
        } else {
            "#version 140\n"
        };
        // eframe runs creation, painting and destruction on the thread with the live GL context.
        unsafe {
            let program = gl.create_program()?;
            let mut shaders = Vec::new();
            let compiled = (|| {
                for (kind, source) in [
                    (glow::VERTEX_SHADER, VERTEX),
                    (glow::FRAGMENT_SHADER, FRAGMENT),
                ] {
                    let shader = gl.create_shader(kind)?;
                    shaders.push(shader);
                    gl.shader_source(shader, &format!("{header}{source}"));
                    gl.compile_shader(shader);
                    if !gl.get_shader_compile_status(shader) {
                        return Err(gl.get_shader_info_log(shader));
                    }
                    gl.attach_shader(program, shader);
                }
                gl.link_program(program);
                if !gl.get_program_link_status(program) {
                    return Err(gl.get_program_info_log(program));
                }
                Ok(())
            })();
            for shader in shaders {
                gl.delete_shader(shader);
            }
            if let Err(err) = compiled {
                gl.delete_program(program);
                return Err(err);
            }
            let vao = gl
                .create_vertex_array()
                .inspect_err(|_| gl.delete_program(program))?;
            let scene = gl.create_texture().inspect_err(|_| {
                gl.delete_vertex_array(vao);
                gl.delete_program(program);
            })?;
            gl.bind_texture(glow::TEXTURE_2D, Some(scene));
            for (key, value) in [
                (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
                (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, key, value as i32);
            }
            gl.bind_texture(glow::TEXTURE_2D, None);
            Ok(Arc::new(Mutex::new(Self {
                program,
                vao,
                scene,
                size: [0, 0],
            })))
        }
    }

    pub fn paint(pass: &Arc<Mutex<Self>>, painter: &egui::Painter, rect: egui::Rect) {
        let pass = Arc::clone(pass);
        painter.add(egui::PaintCallback {
            rect,
            callback: Arc::new(egui_glow::CallbackFn::new(move |info, painter| {
                let v = info.viewport_in_pixels();
                if v.width_px <= 0 || v.height_px <= 0 {
                    return;
                }
                let mut pass = pass.lock().unwrap();
                let gl = painter.gl();
                // Read the rendered viewport on the GPU; only resize its backing texture on a size change.
                unsafe {
                    gl.active_texture(glow::TEXTURE0);
                    gl.bind_texture(glow::TEXTURE_2D, Some(pass.scene));
                    let size = [v.width_px, v.height_px];
                    if pass.size != size {
                        gl.copy_tex_image_2d(
                            glow::TEXTURE_2D,
                            0,
                            glow::RGBA,
                            v.left_px,
                            v.from_bottom_px,
                            size[0],
                            size[1],
                            0,
                        );
                        pass.size = size;
                    } else {
                        gl.copy_tex_sub_image_2d(
                            glow::TEXTURE_2D,
                            0,
                            0,
                            0,
                            v.left_px,
                            v.from_bottom_px,
                            size[0],
                            size[1],
                        );
                    }
                    gl.use_program(Some(pass.program));
                    gl.bind_vertex_array(Some(pass.vao));
                    gl.disable(glow::BLEND);
                    gl.draw_arrays(glow::TRIANGLES, 0, 3);
                }
                // egui_glow restores its viewport, program, blend state and VAO after each callback.
            })),
        });
    }
    pub fn destroy(&self, gl: &glow::Context) {
        unsafe {
            gl.delete_texture(self.scene);
            gl.delete_vertex_array(self.vao);
            gl.delete_program(self.program);
        }
    }
}
