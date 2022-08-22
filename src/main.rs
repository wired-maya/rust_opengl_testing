#[macro_use] extern crate failure;

extern crate sdl2;
extern crate gl;

pub mod render_gl;
pub mod resources;

use resources::Resources;
use std::path::Path;
use std::fmt::Write;

fn main() {
    if let Err(e) = run() {
        println!("{}", failure_to_string(e));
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
    
    // Set up shader program
    let shader_program = render_gl::Program::from_res(&gl, &res, "shaders/triangle").unwrap();

    // Set up vertex buffer object

    let vertices: Vec<f32> = vec![
        // positions      // colors
        0.5, -0.5, 0.0,   1.0, 0.0, 0.0,   // bottom right
       -0.5, -0.5, 0.0,   0.0, 1.0, 0.0,   // bottom left
        0.0,  0.5, 0.0,   0.0, 0.0, 1.0,   // top
    ];

    let mut vbo: gl::types::GLuint = 0;
    unsafe {
        gl.GenBuffers(1, &mut vbo);
    }

    unsafe {
        gl.BindBuffer(gl::ARRAY_BUFFER, vbo);
        gl.BufferData(
            gl::ARRAY_BUFFER, // Target
            (vertices.len() * std::mem::size_of::<f32>()) as gl::types::GLsizeiptr, // Size of data in bytes
            vertices.as_ptr() as *const gl::types::GLvoid, // Pointer to data
            gl::STATIC_DRAW, // Usage
        );
        gl.BindBuffer(gl::ARRAY_BUFFER, 0); // Unbind the buffer
    }

    // Set up vertex array object

    let mut vao: gl::types::GLuint = 0;
    unsafe {
        gl.GenVertexArrays(1, &mut vao);
    }

    unsafe {
        gl.BindVertexArray(vao);
        gl.BindBuffer(gl::ARRAY_BUFFER, vbo);
        
        gl.EnableVertexAttribArray(0); // This is "layout (location = 0)" in vertex shader
        gl.VertexAttribPointer(
            0, // Index of the generic vertex attribute ("layout (location = 0)")
            3, // The number of components per generic vertex attribute
            gl::FLOAT, // Data type
            gl::FALSE, // Normalized (int-to-float conversion)
            (6 * std::mem::size_of::<f32>()) as gl::types::GLint, // Stride (byte offset between consecutive attributes)
            std::ptr::null(), // Offset of the first component
        );

        gl.EnableVertexAttribArray(1); // This is "layout (location = 0)" in vertex shader
        gl.VertexAttribPointer(
            1, // Index of the generic vertex attribute ("layout (location = 0)")
            3, // The number of components per generic vertex attribute
            gl::FLOAT, // Data type
            gl::FALSE, // Normalized (int-to-float conversion)
            (6 * std::mem::size_of::<f32>()) as gl::types::GLint, // Stride (byte offset between consecutive attributes)
            (3 * std::mem::size_of::<f32>()) as *const gl::types::GLvoid // Offset of the first component
        );

        gl.BindBuffer(gl::ARRAY_BUFFER, 0);
        gl.BindVertexArray(0);
    }

    // Set up shared state for window

    unsafe {
        gl.Viewport(0, 0, 900, 700);
        gl.ClearColor(0.3, 0.3, 0.5, 1.0);
    }

    // Main loop

    let mut event_pump = sdl.event_pump().unwrap();

    'main: loop {
        // Event handling
        for _event in event_pump.poll_iter() {
            match _event {
                sdl2::event::Event::Quit { .. } => break 'main,
                _ => {}
            }
        }

        // Paint background

        unsafe {
            gl.Clear(gl::COLOR_BUFFER_BIT);
        }

        // Draw triangle

        shader_program.set_used();
        unsafe {
            gl.BindVertexArray(vao);
            gl.DrawArrays(
                gl::TRIANGLES, // Mode
                0, //Starting index in the enabled arrays
                3, // Number of indices to be rendered
            );
        }

        window.gl_swap_window();
    }

    Ok(())
}

pub fn failure_to_string(e: failure::Error) -> String {
    let mut result = String::new();

    for (i, cause) in e.iter_chain().collect::<Vec<_>>().into_iter().rev().enumerate() {
        if i > 0 {
            let _ = writeln!(&mut result, "   Which caused the following issue:");
        }
        let _ = write!(&mut result, "{}", cause);
        if let Some(backtrace) = cause.backtrace() {
            let backtrace_str = format!("{}", backtrace);
            if backtrace_str.len() > 0 {
                let _ = writeln!(&mut result, " This happened at {}", backtrace);
            } else {
                let _ = writeln!(&mut result);
            }
        } else {
            let _ = writeln!(&mut result);
        }
    }

    result
}