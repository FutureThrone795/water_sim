#[macro_use]
extern crate glium;
use glium::Surface;

mod vertex_def;
mod make_buffers;
mod particle;
mod stage;

use vertex_def::Vertex;
use make_buffers::make_buffers;

use std::time::Instant;
use std::fs;

fn main() {
    let event_loop = glium::winit::event_loop::EventLoop::builder()
        .build()
        .expect("event loop building");
    let (window, display) = glium::backend::glutin::SimpleWindowBuilder::new()
        .with_title("Water sim")
        .build(&event_loop);

    window.set_fullscreen(Some(glium::winit::window::Fullscreen::Borderless(None)));
    window.set_cursor_visible(false);

    let mut t: f32 = 0.0f32; 

    let vertex_shader_src = fs::read_to_string("src/vertex_shader.glsl").expect("Unable to read vertex shader source");
    let vertex_shader_src = vertex_shader_src.as_str();
    let fragment_shader_src = fs::read_to_string("src/fragment_shader.glsl").expect("Unable to read fragment shader source");
    let fragment_shader_src = fragment_shader_src.as_str();

    let program = glium::Program::from_source(&display, vertex_shader_src, fragment_shader_src, None).unwrap();

    let mut prev_instant = Instant::now();

    #[allow(deprecated)]
    event_loop.run(move |ev, window_target| {
        match ev {
            glium::winit::event::Event::WindowEvent { event, .. } => match event {
                glium::winit::event::WindowEvent::CloseRequested => window_target.exit(),
                glium::winit::event::WindowEvent::RedrawRequested => {
                    let instant_now = Instant::now();
                    let deltatime = instant_now.duration_since(prev_instant).as_secs_f32() * 250.0;
                    prev_instant = instant_now;
                    t += deltatime * 0.001;

                    let mut target = display.draw();
                    target.clear_color(t % 1.0, 0.0, 0.0, 1.0);

                    let uniforms = uniform! {
                        time: t
                    };

                    target.draw(&vertex_buffer, &indices, &program, &uniforms, &Default::default()).unwrap();

                    target.finish().unwrap();
                },
                glium::winit::event::WindowEvent::Resized(window_size) => {
                    display.resize(window_size.into());
                },
                glium::winit::event::WindowEvent::KeyboardInput { device_id: _, event, is_synthetic: _ } => {
                    match event.physical_key {
                        glium::winit::keyboard::PhysicalKey::Code(glium::winit::keyboard::KeyCode::Escape) => {
                            window_target.exit();
                        }
                        _ => ()
                    }
                },
                _ => (),
            },
            glium::winit::event::Event::AboutToWait => {
                window.request_redraw();
            },
            _ => (),
        }
    })
    .unwrap();
}
