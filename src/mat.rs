use core::fmt;
use std::ops;

#[derive(Debug, PartialEq, Clone)]
pub struct Mat {
    data: Vec<f64>,
    rows: usize,
    cols: usize,
}

#[derive(Debug, PartialEq, Clone)]
pub enum MatError {
    DimensionMismatch,
}

impl fmt::Display for Mat {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "Mat ({} x {}):", self.rows, self.cols)?;
        for y in 0..self.rows {
            for x in 0..self.cols {
                write!(f, "{:.2} ", self.get(y, x))?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl Mat {
    pub fn new(rows: usize, cols: usize) -> Self {
        Mat {
            data: vec![0.0; rows * cols],
            rows,
            cols,
        }
    }

    pub fn from_vec(data: Vec<f64>, rows: usize, cols: usize) -> Self {
        assert_eq!(data.len(), rows * cols);
        Mat { data, rows, cols }
    }

    pub fn get(&self, row: usize, col: usize) -> f64 {
        self.data[row * self.cols + col]
    }

    pub fn set(&mut self, row: usize, col: usize, value: f64) {
        self.data[row * self.cols + col] = value;
    }

    pub fn transpose(&self) -> Mat {
        let mut result = Mat::new(self.cols, self.rows);
        for y in 0..self.rows {
            for x in 0..self.cols {
                result.set(x, y, self.get(y, x));
            }
        }
        result
    }

    pub fn is_square(&self) -> bool {
        self.rows == self.cols
    }

    pub fn try_add_inplace(&mut self, other: &Mat) -> Result<(), MatError> {
        if self.rows != other.rows || self.cols != other.cols {
            return Err(MatError::DimensionMismatch);
        }

        for (a, b) in self.data.iter_mut().zip(other.data.iter()) {
            *a += *b;
        }
        Ok(())
    }

    pub fn try_add(&self, other: &Mat) -> Result<Mat, MatError> {
        if self.rows != other.rows || self.cols != other.cols {
            return Err(MatError::DimensionMismatch);
        }

        let data = self
            .data
            .iter()
            .zip(other.data.iter())
            .map(|(a, b)| a + b)
            .collect();

        Ok(Mat {
            data,
            rows: self.rows,
            cols: self.cols,
        })
    }

    pub fn try_mul(&self, other: &Mat) -> Result<Mat, MatError> {
        if self.cols != other.rows {
            return Err(MatError::DimensionMismatch);
        }

        let mut result = Mat::new(self.rows, other.cols);

        for y in 0..self.rows {
            for x in 0..other.cols {
                let mut sum = 0.0;
                for x_o in 0..self.cols {
                    sum += self.get(y, x_o) * other.get(x_o, x);
                }
                result.set(y, x, sum);
            }
        }

        Ok(result)
    }
}

impl ops::Add for &Mat {
    type Output = Mat;

    // Add two matrices element-wise
    fn add(self, other: &Mat) -> Mat {
        assert_eq!(self.rows, other.rows);
        assert_eq!(self.cols, other.cols);

        let data = self
            .data
            .iter()
            .zip(other.data.iter())
            .map(|(a, b)| a + b)
            .collect();

        Mat {
            data,
            rows: self.rows,
            cols: self.cols,
        }
    }
}

impl ops::Mul for &Mat {
    type Output = Mat;

    fn mul(self, other: &Mat) -> Mat {
        self.try_mul(other)
            .expect("Matrix multiplication dimension mismatch")
    }
}

impl ops::Add for Mat {
    type Output = Mat;

    fn add(self, other: Mat) -> Mat {
        self.try_add(&other)
            .expect("Matrix addition dimension mismatch")
    }
}

impl ops::Mul for Mat {
    type Output = Mat;

    fn mul(self, other: Mat) -> Mat {
        self.try_mul(&other)
            .expect("Matrix multiplication dimension mismatch")
    }
}

impl ops::AddAssign<&Mat> for Mat {
    fn add_assign(&mut self, other: &Mat) {
        self.try_add_inplace(other)
            .expect("Matrix addition dimension mismatch");
    }
}

impl ops::MulAssign<Mat> for Mat {
    fn mul_assign(&mut self, other: Mat) {
        let result = &*self * &other;
        *self = result;
    }
}

impl ops::MulAssign<&Mat> for Mat {
    fn mul_assign(&mut self, other: &Mat) {
        let result = &*self * other;
        *self = result;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ml_scratch_macro::mat;

    #[test]
    fn mat_new() {
        let mat = Mat::new(2, 2);
        assert_eq!(mat.rows, 2);
        assert_eq!(mat.cols, 2);
        assert_eq!(mat.get(0, 0), 0.0);
        assert_eq!(mat.get(1, 0), 0.0);
        assert_eq!(mat.get(0, 1), 0.0);
        assert_eq!(mat.get(1, 1), 0.0);
    }

    #[test]
    fn mat_add() {
        let a = mat![
            1, 2;
            3, 4
        ];
        let b = mat![
            5, 6;
            7, 8
        ];
        let c = &a + &b;
        assert_eq!(
            c,
            mat![
                6, 8;
                10, 12
            ]
        );
        let mut c = a.clone();
        c += &b;
        assert_eq!(
            c,
            mat![
                6, 8;
                10, 12
            ]
        );
        let d = mat![
            1, 2, 4;
            3, 4, 5
        ];
        let c = d.clone();
        let res = c.try_add(&a);
        assert_eq!(res, Err(MatError::DimensionMismatch));
    }

    #[test]
    fn mat_mul() {
        let a = mat![
            1, 2;
            3, 4;
            5, 8
        ];
        let b = mat![
            5, 6, 5;
            7, 8, 1
        ];
        let c = &a * &b;
        assert_eq!(
            c,
            mat![
                19, 22, 7;
                43, 50, 19;
                81, 94, 33
            ]
        );
        let mut c = a.clone();
        c *= &b;
        assert_eq!(
            c,
            mat![
                19, 22, 7;
                43, 50, 19;
                81, 94, 33
            ]
        );
        let d = mat![
            1, 2;
            3, 4
        ];
        let c = d.clone();
        let res = c.try_mul(&a);
        assert_eq!(res, Err(MatError::DimensionMismatch));
    }

    #[test]
    fn mat_macro() {
        let mat = mat![
            1.0, 2.0;
            3.0, 4.0
        ];
        assert_eq!(mat, Mat::from_vec(vec![1.0, 2.0, 3.0, 4.0], 2, 2));
        let mat = mat![
            (5 + 7), 2.0;
            3.0, (4 / 2)
        ];
        assert_eq!(mat, Mat::from_vec(vec![12.0, 2.0, 3.0, 2.0], 2, 2));
    }
}
