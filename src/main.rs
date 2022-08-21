extern crate sdl2;
extern crate gl;

pub mod render_gl;

use std::ffi::CString;

fn main() {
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
    let _gl = gl::load_with(|s| video_subsystem.gl_get_proc_address(s) as *const std::os::raw::c_void);
    
    // Set up shader program

    // Load shaders from local files
    let vert_shader = render_gl::Shader::from_vert_source(
        &CString::new(include_str!("triangle.vert")).unwrap()
    ).unwrap();
    let frag_shader = render_gl::Shader::from_frag_source(
        &CString::new(include_str!("triangle.frag")).unwrap()
    ).unwrap();

    // Link shaders into a program and use it
    let shader_program = render_gl::Program::from_shaders(
        &[vert_shader, frag_shader]
    ).unwrap();

    // Set up vertex buffer object

    let vertices: Vec<f32> = vec![
        // positions      // colors
        0.5,  0.5, 0.0,   1.0, 0.0, 0.0,   // bottom right
        0.5, -0.5, 0.0,   0.0, 1.0, 0.0,   // bottom left
       -0.0,  0.5, 0.0,   0.0, 0.0, 1.0,   // top
        // positions      // colors
    //     0.5, -0.5, 0.0,   1.0, 0.0, 0.0,   // bottom right
    //    -0.5, -0.5, 0.0,   0.0, 1.0, 0.0,   // bottom left
    //    -0.5,  0.5, 0.0,   0.0, 0.0, 1.0    // top
    ];

    let mut vbo: gl::types::GLuint = 0;
    unsafe {
        gl::GenBuffers(1, &mut vbo);
    }

    unsafe {
        gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
        gl::BufferData(
            gl::ARRAY_BUFFER, // Target
            (vertices.len() * std::mem::size_of::<f32>()) as gl::types::GLsizeiptr, // Size of data in bytes
            vertices.as_ptr() as *const gl::types::GLvoid, // Pointer to data
            gl::STATIC_DRAW, // Usage
        );
        gl::BindBuffer(gl::ARRAY_BUFFER, 0); // Unbind the buffer
    }

    // Set up vertex array object

    let mut vao: gl::types::GLuint = 0;
    unsafe {
        gl::GenVertexArrays(1, &mut vao);
    }

    unsafe {
        gl::BindVertexArray(vao);
        gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
        
        gl::EnableVertexAttribArray(0); // This is "layout (location = 0)" in vertex shader
        gl::VertexAttribPointer(
            0, // Index of the generic vertex attribute ("layout (location = 0)")
            3, // The number of components per generic vertex attribute
            gl::FLOAT, // Data type
            gl::FALSE, // Normalized (int-to-float conversion)
            (6 * std::mem::size_of::<f32>()) as gl::types::GLint, // Stride (byte offset between consecutive attributes)
            std::ptr::null(), // Offset of the first component
        );

        gl::EnableVertexAttribArray(1); // This is "layout (location = 0)" in vertex shader
        gl::VertexAttribPointer(
            1, // Index of the generic vertex attribute ("layout (location = 0)")
            3, // The number of components per generic vertex attribute
            gl::FLOAT, // Data type
            gl::FALSE, // Normalized (int-to-float conversion)
            (6 * std::mem::size_of::<f32>()) as gl::types::GLint, // Stride (byte offset between consecutive attributes)
            (3 * std::mem::size_of::<f32>()) as *const gl::types::GLvoid // Offset of the first component
        );

        gl::BindBuffer(gl::ARRAY_BUFFER, 0);
        gl::BindVertexArray(0);
    }

    // Set up shared state for window

    unsafe {
        gl::Viewport(0, 0, 900, 700);
        gl::ClearColor(0.3, 0.3, 0.5, 1.0);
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
            gl::Clear(gl::COLOR_BUFFER_BIT);
        }

        // Draw triangle

        shader_program.set_used();
        unsafe {
            gl::BindVertexArray(vao);
            gl::DrawArrays(
                gl::TRIANGLES, // Mode
                0, //Starting index in the enabled arrays
                3, // Number of indices to be rendered
            );
        }

        window.gl_swap_window();
    }
}