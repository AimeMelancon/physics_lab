#[derive(Clone, Copy)]
pub struct Ve3{
    x : f64,
    y : f64,
    z : f64
}

impl Ve3{
    /**
        * @brief Creates a new vector with the given coordinates.
        * 
        * @param x The x coordinate of the vector.
        * @param y The y coordinate of the vector.
        * @param z The z coordinate of the vector.
        * @return A new vector with the given coordinates.
        */
    pub fn new(x : f64, y:f64, z:f64) -> Self{
        Self{
            x,
            y,
            z   
        }
    }
    /**
        * @brief Creates a new vector from x and y coordinates.
        * 
        * @param x The x coordinate of the vector.
        * @param y The y coordinate of the vector.
        * @return A new vector with the given coordinates.
        */
    // Constructors to a 2D vector in a 3D space
    pub fn from_xy(x: f64, y: f64) -> Self {
        Self::new(x, y, 0.0)
    }

    pub fn from_xz(x: f64, z: f64) -> Self {
        Self::new(x, 0.0, z)
    }

    pub fn from_yz(y: f64, z: f64) -> Self {
        Self::new(0.0, y, z)
    }
    pub fn zero() -> Self{
        Self{
            x:0.0,
            y:0.0,
            z:0.0   
        }
    }
    pub fn unit_x() -> Self{
        Self{
            x:1.0,
            y:0.0,
            z:0.0   
        }
    }
    pub fn unit_y() -> Self{
        Self{
            x:0.0,
            y:1.0,
            z:0.0   
        }
    }
    pub fn unit_z() -> Self{
        Self{
            x:0.0,
            y:0.0,
            z:1.0   
        }
    }

    // Setters  
    pub fn set(&mut self, x : f64, y:f64, z:f64){
        self.x = x;
        self.y = y;
        self.z = z;
    }
    pub fn set_x(&mut self, x : f64){
        self.x = x;
    }
    pub fn set_y(&mut self, y : f64){
        self.y = y;
    }
    pub fn set_z(&mut self, z : f64){   
        self.z = z;
    }  
    // Getters
    pub fn get_x(&self) -> f64{
        return self.x;
    }
    pub fn get_y(&self) -> f64{
        return self.y;
    }
    pub fn get_z(&self) -> f64{
        return self.z;
    }
    //functions
    pub fn cross_p(&self, ve :&Ve3) -> Ve3{
        return Self::new(self.y*ve.z-self.z*ve.y,self.z*ve.x-self.x*ve.z,self.x*ve.y-self.y*ve.x);
    }
    pub fn norm(&self)->f64{
        return (self.x*self.x+self.y*self.y+self.z*self.z).sqrt();
    }

    /**
        * @brief Normalizes the vector.
        * 
        * @return The normalized vector, or None if the vector is a zero vector.
        */
    pub fn normalize(&self) -> Option<Self> {
        let n = self.norm();

        if n == 0.0 {
            return None;
        }

        Some(Self::new(self.x / n, self.y / n, self.z / n))
    }

    pub fn dot_p(&self, ve :&Ve3) -> f64{
        return self.x*ve.x+self.y*ve.y+self.z*ve.z;
    }

    pub fn add_p(&mut self, ve :&Ve3) {
        
        self.x = self.x + ve.x;
        self.y=  self.y + ve.y;
        self.z= self.z + ve.z;
    }

    pub fn sub_p(&mut self, ve :&Ve3){
        self.x = self.x - ve.x;
        self.y=  self.y - ve.y;
        self.z= self.z - ve.z;
    }

    pub fn scale_p(&mut self, s :f64){
        self.x = self.x * s;
        self.y=  self.y * s;
        self.z=  self.z * s;
    }

    pub fn div_p(&mut self, s :f64){
        if s != 0.0 {
            self.x = self.x / s;
            self.y=  self.y / s;
            self.z=  self.z / s;
        }
    }

}

impl std::fmt::Display for Ve3 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match f.precision() {
            Some(p) => write!(f, "[{:.*}, {:.*}, {:.*}]", p, self.x, p, self.y, p, self.z),
            None => write!(f, "[{}, {}, {}]", self.x, self.y, self.z),
        }
    }
}