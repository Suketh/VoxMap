mod air;
pub use air::Air;
use air::{AirView, HeightTile};
use eframe::{
    egui, egui_glow,
    glow::{self, HasContext},
};
use std::sync::{Arc, Mutex};

/// The pass only sees the world canvas. Labels, tools and selection outlines are painted afterwards.
pub struct Sunlight {
    program: glow::Program,
    uniforms: Uniforms,
    vao: glow::VertexArray,
    scene: glow::Texture,
    relief: glow::Texture,
    uploaded: Option<Arc<HeightTile>>,
    size: [i32; 2],
}

struct Uniforms {
    sunlight: Option<glow::UniformLocation>,
    heights: Option<glow::UniformLocation>,
    grid: Option<glow::UniformLocation>,
    tile: Option<glow::UniformLocation>,
    camera: Option<glow::UniformLocation>,
    axes: Option<glow::UniformLocation>,
    air: Option<glow::UniformLocation>,
    dusk_x: Option<glow::UniformLocation>,
    light_count: Option<glow::UniformLocation>,
    lights: Option<glow::UniformLocation>,
    aspect: Option<glow::UniformLocation>,
}

const VERTEX: &str = "
out vec2 uv;
out float airLight;
out vec2 terrainLight; // sun occlusion and signed slope facing the light
out float worldX;
uniform bool sunlight;
uniform ivec2 grid;
uniform sampler2D heights;
uniform vec4 tile; // xy = lower corner in world cells, z = inverse extent, w = highest elevation
uniform vec4 camera; // xy = centre on the sea plane, zw = viewport span in world cells
uniform vec4 axes; // cos, sin, tilt, relief
uniform vec3 air; // near plane, haze strength and relief strength

float elevation(vec2 base, float z) {
    vec2 world = base + axes.yx * (z * axes.w / axes.z);
    return textureLod(heights,(world-tile.xy)*tile.z,0.0).r * 127.5;
}
void main() {
    airLight = 0.0;
    terrainLight = vec2(0.0);
    if (grid.x == 0) {
        uv = vec2((gl_VertexID == 1) ? 2.0 : 0.0, (gl_VertexID == 2) ? 2.0 : 0.0);
        float across = (uv.x - 0.5) * camera.z;
        float down = (0.5 - uv.y) * camera.w;
        vec2 base = camera.xy + vec2(axes.x,-axes.y)*across + axes.yx*(down/axes.z);
        worldX = base.x;
    } else {
        uv = vec2(gl_VertexID / 2, gl_InstanceID + (gl_VertexID % 2)) / vec2(grid);
        float across = (uv.x - 0.5) * camera.z;
        float down = (0.5 - uv.y) * camera.w;
        vec2 base = camera.xy + vec2(axes.x,-axes.y)*across + axes.yx*(down/axes.z);
        // March from the camera side to the first intersection. A near ridge
        // can occupy the same screen row as a distant, lower valley.
        float upper = tile.w, lower = 0.0;
        for (int i=1; i<=20; i++) {
            lower = tile.w * (1.0-float(i)/20.0);
            if (lower <= elevation(base,lower)) break;
            upper = lower;
        }
        for (int i=0; i<4; i++) {
            float mid = 0.5*(upper+lower);
            if (mid > elevation(base,mid)) upper=mid; else lower=mid;
        }
        float depth = (down + lower*axes.w)/axes.z;
        airLight = air.y * 0.53 * smoothstep(1.8,29.0,air.x-depth);
        vec2 hit = base + axes.yx * (lower*axes.w/axes.z);
        worldX = hit.x;
        if (sunlight) {
            vec2 sunward = vec2(-1.0, 0.55);
            vec2 hitUV = (hit - tile.xy) * tile.z;
            // Read the bare land (green), comparing opposite shoulders of the
            // slope at the same physical spacing even as the height tile changes.
            float span = max(1.5, 1.0 / (tile.z * float(textureSize(heights,0).x)));
            vec2 shoulder = sunward * span * tile.z;
            float toward = textureLod(heights,hitUV + shoulder,0.0).g * 127.5;
            float away = textureLod(heights,hitUV - shoulder,0.0).g * 127.5;
            terrainLight.y = air.z * clamp((away-toward)/(span*6.0), -1.0, 1.0);
            for (int i=1; i<=8; i++) {
                float dist = 0.5*float(i*i);
                float ridge = textureLod(heights, hitUV+sunward*dist*tile.z,0.0).g*127.5;
                float obstruction = ridge - (lower + dist*2.45);
                terrainLight.x = max(terrainLight.x, smoothstep(0.35,1.8+0.22*dist,obstruction));
            }
            terrainLight.x *= air.z;
        }
    }
    gl_Position = vec4(uv * 2.0 - 1.0, 0.0, 1.0);
}";
const FRAGMENT: &str = "
uniform sampler2D scene;
in vec2 uv;
in float airLight;
in vec2 terrainLight;
in float worldX;
uniform bool sunlight;
uniform float dusk_x;
uniform int light_count;
uniform vec4 lights[64];
uniform float aspect;
out vec4 color;
float luminance(vec3 c) { return dot(c, vec3(0.2126, 0.7152, 0.0722)); }
vec3 glowAt(vec2 p) {
    vec3 c = texture(scene, p).rgb;
    return c * smoothstep(0.66, 0.96, luminance(c));
}
void main() {
    vec3 c = texture(scene, uv).rgb;
    float night = (dusk_x > 0.0) ? smoothstep(dusk_x - 3.5, dusk_x + 3.5, worldX) : 0.0;
    vec3 sky = mix(vec3(0.70, 0.80, 0.85), vec3(0.08, 0.11, 0.19), night);
    vec3 fireLight = vec3(0.0);
    float fireCore = 0.0;
    for (int i = 0; i < 64; i++) {
        if (i >= light_count) break;
        vec2 delta = (uv - lights[i].xy) * vec2(aspect, 1.0);
        float d = length(delta) / max(lights[i].z, 0.001);
        float falloff = exp(-d * d * 3.6) * (1.0 - smoothstep(0.0, 1.6, d));
        fireLight += vec3(1.0, 0.56, 0.20) * falloff * lights[i].w;
        fireCore = max(fireCore, (1.0 - smoothstep(0.02, 0.16, d)) * min(lights[i].w, 1.4));
    }
    if (!sunlight) {
        vec3 base_c = mix(c, c * vec3(0.06, 0.08, 0.14), night * (1.0 - fireCore));
        base_c += c * fireLight * 2.2 + fireLight * 0.10;
        color = vec4(mix(clamp(base_c, 0.0, 1.0), sky, airLight), 1.0);
        return;
    }
    float l = luminance(c);
    float sun = smoothstep(0.18, 0.87, l);
    vec3 tint = mix(vec3(0.91, 0.96, 1.06), vec3(1.12, 1.053, 0.94), sun);
    vec3 lit = (mix(vec3(l), c, 1.075) - 0.42) * 1.055 + 0.42;
    vec2 d = vec2(3.5) / vec2(textureSize(scene, 0));
    vec3 glow = (glowAt(uv+d) + glowAt(uv-d) + glowAt(uv+vec2(d.x,-d.y)) + glowAt(uv+vec2(-d.x,d.y))) * 0.016 * (1.0 - night);
    vec3 skylight = mix(vec3(1.0),vec3(0.67,0.77,0.89),terrainLight.x);
    vec3 slope = 1.0 + vec3(0.13,0.092,0.055) * terrainLight.y;
    vec3 dayColor = lit * tint * skylight * slope;
    vec3 nightColor = mix(lit * vec3(0.055, 0.075, 0.13), c * vec3(1.08, 1.02, 0.92), fireCore);
    vec3 shaded = mix(dayColor, nightColor, night);
    shaded += clamp(lit, 0.0, 1.0) * fireLight * 2.3 + fireLight * 0.11;
    color = vec4(mix(clamp(shaded + glow*(1.0-c*0.55), 0.0, 1.0), sky, airLight), 1.0);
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
            let relief = gl.create_texture().inspect_err(|_| {
                gl.delete_texture(scene);
                gl.delete_vertex_array(vao);
                gl.delete_program(program);
            })?;
            for tex in [scene, relief] {
                gl.bind_texture(glow::TEXTURE_2D, Some(tex));
                for (key, value) in [
                    (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
                    (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                    (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                    (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
                ] {
                    gl.tex_parameter_i32(glow::TEXTURE_2D, key, value as i32);
                }
            }
            // Keep the sampler complete even when the first view has no haze.
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RG8 as i32,
                1,
                1,
                0,
                glow::RG,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(None),
            );
            gl.bind_texture(glow::TEXTURE_2D, None);
            Ok(Arc::new(Mutex::new(Self {
                program,
                uniforms: Uniforms {
                    sunlight: gl.get_uniform_location(program, "sunlight"),
                    heights: gl.get_uniform_location(program, "heights"),
                    grid: gl.get_uniform_location(program, "grid"),
                    tile: gl.get_uniform_location(program, "tile"),
                    camera: gl.get_uniform_location(program, "camera"),
                    axes: gl.get_uniform_location(program, "axes"),
                    air: gl.get_uniform_location(program, "air"),
                    dusk_x: gl.get_uniform_location(program, "dusk_x"),
                    light_count: gl.get_uniform_location(program, "light_count"),
                    lights: gl.get_uniform_location(program, "lights"),
                    aspect: gl.get_uniform_location(program, "aspect"),
                },
                vao,
                scene,
                relief,
                uploaded: None,
                size: [0, 0],
            })))
        }
    }

    pub fn paint(
        pass: &Arc<Mutex<Self>>,
        painter: &egui::Painter,
        rect: egui::Rect,
        sunlight: bool,
        haze: bool,
        air: Option<AirView>,
        camera: crate::view::Camera,
        night_after_x: Option<f32>,
        fire_lights: Vec<[f32; 4]>,
    ) {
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
                    gl.uniform_1_i32(pass.uniforms.sunlight.as_ref(), i32::from(sunlight));
                    gl.uniform_1_f32(pass.uniforms.dusk_x.as_ref(), night_after_x.unwrap_or(-1.0));
                    let count = fire_lights.len().min(64);
                    gl.uniform_1_i32(pass.uniforms.light_count.as_ref(), count as i32);
                    gl.uniform_1_f32(
                        pass.uniforms.aspect.as_ref(),
                        v.width_px as f32 / (v.height_px.max(1) as f32),
                    );
                    if count > 0 {
                        let flat: &[f32] = std::slice::from_raw_parts(
                            fire_lights.as_ptr() as *const f32,
                            count * 4,
                        );
                        gl.uniform_4_f32_slice(pass.uniforms.lights.as_ref(), flat);
                    }
                    gl.uniform_1_i32(pass.uniforms.heights.as_ref(), 1);
                    gl.active_texture(glow::TEXTURE1);
                    gl.bind_texture(glow::TEXTURE_2D, Some(pass.relief));
                    if let Some(view) = &air {
                        let tile = &view.tile;
                        if !pass
                            .uploaded
                            .as_ref()
                            .is_some_and(|prev| Arc::ptr_eq(prev, tile))
                        {
                            gl.tex_image_2d(
                                glow::TEXTURE_2D,
                                0,
                                glow::RG8 as i32,
                                air::SIDE as i32,
                                air::SIDE as i32,
                                0,
                                glow::RG,
                                glow::UNSIGNED_BYTE,
                                glow::PixelUnpackData::Slice(Some(&tile.pixels)),
                            );
                            pass.uploaded = Some(tile.clone());
                        }
                        let grid_x = (v.width_px / 14).clamp(16, 160);
                        let grid_y = (v.height_px / 14).clamp(12, 100);
                        gl.uniform_2_i32(pass.uniforms.grid.as_ref(), grid_x, grid_y);
                        gl.uniform_4_f32(
                            pass.uniforms.tile.as_ref(),
                            tile.origin[0] as f32,
                            tile.origin[1] as f32,
                            1. / (tile.step as f32 * air::SIDE as f32),
                            tile.ceiling,
                        );
                        gl.uniform_4_f32(
                            pass.uniforms.camera.as_ref(),
                            view.camera.center[0],
                            view.camera.center[1],
                            view.span[0],
                            view.span[1],
                        );
                        let (cos, sin) = view.camera.axes();
                        gl.uniform_4_f32(
                            pass.uniforms.axes.as_ref(),
                            cos,
                            sin,
                            view.camera.tilt(),
                            view.camera.relief(),
                        );
                        gl.uniform_3_f32(
                            pass.uniforms.air.as_ref(),
                            view.near_plane,
                            if haze { view.strength } else { 0. },
                            view.strength,
                        );
                        gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 2 * (grid_x + 1), grid_y);
                    } else {
                        gl.uniform_2_i32(pass.uniforms.grid.as_ref(), 0, 0);
                        let (cos, sin) = if camera.voxel {
                            camera.axes()
                        } else {
                            (1., 0.)
                        };
                        gl.uniform_4_f32(
                            pass.uniforms.camera.as_ref(),
                            camera.center[0],
                            camera.center[1],
                            rect.width() / camera.scale,
                            rect.height() / camera.scale,
                        );
                        gl.uniform_4_f32(
                            pass.uniforms.axes.as_ref(),
                            cos,
                            sin,
                            if camera.voxel { camera.tilt() } else { 1. },
                            camera.relief(),
                        );
                        gl.uniform_3_f32(pass.uniforms.air.as_ref(), 0., 0., 0.);
                        gl.draw_arrays(glow::TRIANGLES, 0, 3);
                    }
                    gl.bind_texture(glow::TEXTURE_2D, None);
                    gl.active_texture(glow::TEXTURE0);
                }
                // egui_glow restores its viewport, program, blend state and VAO after each callback.
            })),
        });
    }
    pub fn destroy(&self, gl: &glow::Context) {
        unsafe {
            gl.delete_texture(self.scene);
            gl.delete_texture(self.relief);
            gl.delete_vertex_array(self.vao);
            gl.delete_program(self.program);
        }
    }
}
