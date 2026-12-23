pub struct Render {
    pub fps: u8,
}

impl Render {
    pub fn new(fps: u8) -> Self{
        return Self {fps: fps}
    }
    
    pub fn do_frame(&self) {
        
    }
}