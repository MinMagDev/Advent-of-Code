use std::isize;

pub struct Matrix<T: Clone> {
    mat: Vec<T>,
    width: u64,
    height: u64,
}

impl<T: Clone> Matrix<T> {
    pub fn new(rows: u64, columns: u64, standard: T) -> Matrix<T> {
        let size = columns * rows;
        let mat = vec![standard; size as usize];
        //       println!"Initialize m of size {}", mat.len());
        Matrix {
            mat,
            width: columns,
            height: rows,
        }
    }

    pub fn initialize_fst_rows(&mut self, top: T, left: T, corner: T) {
        self.set(0, 0, corner);
        for column in 1..(self.width) {
            self.set(0, column, top.clone());
        }
        for row in 1..(self.height) {
            self.set(row, 0, left.clone());
        }
    }

    pub fn set(&mut self, row: u64, column: u64, val: T) {
        //println!("Indices n: {}, m: {}", n, m);
        //println!("with width and height = ({},{})", self.width, self.height);
        //println!("Matrix size: {}", self.mat.lecolumn());

        let x = self.calc_coords(row, column);
        self.mat[x as usize] = val;
    }

    pub fn get(&self, row: u64, column: u64) -> Option<&T> {
        let x = self.calc_coords(row, column);
        self.mat.get(x as usize)
    }

    fn calc_coords(&self, row: u64, column: u64) -> u64 {
        row * self.width + column
    }

    pub fn get_last(&self) -> Option<&T> {
        //self.get(self.width - 1, self.height - 1)
        self.mat.get(self.mat.len() - 1)
    }

    pub fn get_width(&self) -> u64 {self.width}
    pub fn get_height(&self) -> u64 {self.height}
}

impl Matrix<isize> {
    pub fn print(&self) {
        for row in 0..(self.height) {
            for column in 0..(self.width) {
                let cell = self.get(row, column);
                match cell {
                    Some(t) => print!("{} ", *t),
                    None => print!("  "),
                }
            }
            println!()
        }
    }
    pub fn initialize_distance_matrix<T>(&mut self, penalty: isize) {
        for column in 0..(self.width) {
            let pos: isize = column.try_into().unwrap();
            self.set(0, column, penalty * pos * -1);
        }
        for row in 1..(self.height) {
            let pos: isize = row.try_into().unwrap();
            self.set(row, 0, penalty * pos * -1);
        }
    }
}

impl Matrix<u64> {
    pub fn print(&self) {
        for row in 0..(self.height) {
            for column in 0..(self.width) {
                let cell = self.get(row, column);
                match cell {
                    Some(t) => print!("{} ", *t),
                    None => print!("  "),
                }
            }
            println!()
        }
    }
}
