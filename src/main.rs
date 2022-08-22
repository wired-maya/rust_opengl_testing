#[macro_use] extern crate failure;
#[macro_use] extern crate render_gl_derive;

extern crate sdl2;
extern crate gl;
extern crate vec_2_10_10_10;
extern crate nalgebra;

pub mod render_gl;
pub mod resources;

mod triangle;
mod debug;

use resources::Resources;
use std::path::Path;
use nalgebra as na;

fn main() {
    if let Err(e) = run() {
        println!("{}", debug::failure_to_string(e));
    }
}

fn run() -> Result<(), failure::Error> {
    let res = Resources::from_relative_exe_path(Path::new("assets")).unwrap();

    let sdl = sdl2::init().unwrap();
    let video_subsystem = sdl.video().unwrap();

    let gl_attr = video_subsystem.gl_attr();

    gl_attr.set_context_profile(sdl2::video::GLProfile::Core);
    gl_attr.set_context_version(4, 5);

    let window = video_subsystem
        .window("OpenGL Test", 900, 700)
        .opengl()
        .resizable()
        .build()
        .unwrap();

    let _gl_context = window.gl_create_context().unwrap();
    let gl = gl::Gl::load_with(|s| video_subsystem.gl_get_proc_address(s) as *const std::os::raw::c_void);
    
    let triangle = triangle::Triangle::new(&res, &gl)?;

    // Set up shared state for window

    let mut viewport = render_gl::Viewport::for_window(900, 700);
    viewport.set_used(&gl);

    let color_buffer = render_gl::ColorBuffer::from_color(na::Vector3::new(0.3, 0.3, 0.5));
    color_buffer.set_used(&gl);

    // Main loop

    let mut event_pump = sdl.event_pump().unwrap();

    'main: loop {
        // Event handling
        for _event in event_pump.poll_iter() {
            match _event {
                sdl2::event::Event::Quit { .. } => break 'main,
                sdl2::event::Event::Window {
                    win_event: sdl2::event::WindowEvent::Resized(w, h),
                    ..
                } => {
                    viewport.update_size(w, h);
                    viewport.set_used(&gl);
                },
                _ => {}
            }
        }

        // Paint background

        color_buffer.clear(&gl);

        // Draw triangle

        triangle.render(&gl);

        window.gl_swap_window();
    }

    Ok(())
}