//! Dense complex linear algebra (partial-pivoting LU factorization & solve).

use num_complex::Complex64;
use rayon::prelude::*;

use crate::error::SolverError;

/// Row-major dense complex matrix (`n x n`).
#[derive(Debug, Clone)]
pub struct DenseMatrix {
    pub n: usize,
    pub data: Vec<Complex64>,
}

impl DenseMatrix {
    pub fn zeros(n: usize) -> Self {
        Self {
            n,
            data: vec![Complex64::new(0.0, 0.0); n * n],
        }
    }

    #[inline]
    pub fn get(&self, row: usize, col: usize) -> Complex64 {
        self.data[row * self.n + col]
    }

    #[inline]
    pub fn set(&mut self, row: usize, col: usize, val: Complex64) {
        self.data[row * self.n + col] = val;
    }

    #[inline]
    pub fn add_assign(&mut self, row: usize, col: usize, val: Complex64) {
        self.data[row * self.n + col] += val;
    }

    /// Computes `y = A * x` in parallel.
    pub fn matvec(&self, x: &[Complex64]) -> Vec<Complex64> {
        let n = self.n;
        debug_assert_eq!(x.len(), n);
        (0..n)
            .into_par_iter()
            .map(|r| {
                let row = &self.data[r * n..(r + 1) * n];
                let mut sum = Complex64::new(0.0, 0.0);
                for (a, b) in row.iter().zip(x.iter()) {
                    sum += a * b;
                }
                sum
            })
            .collect()
    }

    /// Computes relative residual `||A * x - b||_2 / ||b||_2`.
    pub fn relative_residual(&self, x: &[Complex64], b: &[Complex64]) -> f64 {
        let ax = self.matvec(x);
        let mut num_sq = 0.0;
        let mut den_sq = 0.0;
        for (axi, bi) in ax.iter().zip(b.iter()) {
            num_sq += (axi - bi).norm_sqr();
            den_sq += bi.norm_sqr();
        }
        if den_sq == 0.0 {
            num_sq.sqrt()
        } else {
            (num_sq / den_sq).sqrt()
        }
    }
}

/// LU factorization with partial pivoting (`P * A = L * U`).
#[derive(Debug, Clone)]
pub struct LuFactorization {
    n: usize,
    lu: Vec<Complex64>,
    piv: Vec<usize>,
}

impl LuFactorization {
    /// Factorizes `matrix` using partial pivoting.
    pub fn factorize(matrix: &DenseMatrix) -> Result<Self, SolverError> {
        let n = matrix.n;
        let mut lu = matrix.data.clone();
        let mut piv: Vec<usize> = (0..n).collect();

        for k in 0..n {
            // Find pivot in column k
            let mut max_row = k;
            let mut max_norm = lu[k * n + k].norm_sqr();
            for i in (k + 1)..n {
                let v = lu[i * n + k].norm_sqr();
                if v > max_norm {
                    max_norm = v;
                    max_row = i;
                }
            }
            if max_norm < 1e-30 {
                return Err(SolverError::SingularMatrix(k));
            }

            if max_row != k {
                piv.swap(k, max_row);
                for j in 0..n {
                    lu.swap(k * n + j, max_row * n + j);
                }
            }

            let pivot = lu[k * n + k];
            let inv_pivot = Complex64::new(1.0, 0.0) / pivot;

            // Compute multipliers for rows below k
            for i in (k + 1)..n {
                lu[i * n + k] *= inv_pivot;
            }

            // Update trailing submatrix
            if n - k > 64 {
                let pivot_row: Vec<Complex64> = lu[k * n + (k + 1)..(k + 1) * n].to_vec();
                let tail = &mut lu[(k + 1) * n..];
                tail.par_chunks_mut(n).for_each(|row| {
                    let mult = row[k];
                    if mult != Complex64::new(0.0, 0.0) {
                        for (c, &pv) in pivot_row.iter().enumerate() {
                            row[k + 1 + c] -= mult * pv;
                        }
                    }
                });
            } else {
                for i in (k + 1)..n {
                    let mult = lu[i * n + k];
                    if mult != Complex64::new(0.0, 0.0) {
                        for j in (k + 1)..n {
                            let pv = lu[k * n + j];
                            lu[i * n + j] -= mult * pv;
                        }
                    }
                }
            }
        }

        Ok(Self { n, lu, piv })
    }

    /// Solves `A * x = b` for a single right-hand side.
    pub fn solve(&self, rhs: &[Complex64]) -> Vec<Complex64> {
        let n = self.n;
        debug_assert_eq!(rhs.len(), n);
        let mut x: Vec<Complex64> = self.piv.iter().map(|&p| rhs[p]).collect();

        // Forward substitution (L * y = P * b)
        for i in 1..n {
            let mut sum = x[i];
            let row = i * n;
            for (j, &xj) in x.iter().enumerate().take(i) {
                sum -= self.lu[row + j] * xj;
            }
            x[i] = sum;
        }

        // Back substitution (U * x = y)
        for i in (0..n).rev() {
            let mut sum = x[i];
            let row = i * n;
            for (j, &xj) in x.iter().enumerate().skip(i + 1) {
                sum -= self.lu[row + j] * xj;
            }
            x[i] = sum / self.lu[row + i];
        }

        x
    }

    /// Solves `A * X = B` for multiple right-hand sides in parallel.
    pub fn solve_many(&self, rhss: &[Vec<Complex64>]) -> Vec<Vec<Complex64>> {
        rhss.par_iter().map(|b| self.solve(b)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_complex_linear_system() {
        let mut a = DenseMatrix::zeros(3);
        a.set(0, 0, Complex64::new(2.0, 1.0));
        a.set(0, 1, Complex64::new(-1.0, 0.0));
        a.set(0, 2, Complex64::new(0.0, 0.5));
        a.set(1, 0, Complex64::new(-1.0, 0.2));
        a.set(1, 1, Complex64::new(3.0, -1.0));
        a.set(1, 2, Complex64::new(1.0, 0.0));
        a.set(2, 0, Complex64::new(0.0, -0.5));
        a.set(2, 1, Complex64::new(1.0, 0.3));
        a.set(2, 2, Complex64::new(4.0, 2.0));

        let x_true = vec![
            Complex64::new(1.0, -0.5),
            Complex64::new(-2.0, 1.0),
            Complex64::new(0.5, 0.25),
        ];
        let b = a.matvec(&x_true);
        let lu = LuFactorization::factorize(&a).unwrap();
        let x = lu.solve(&b);
        let res = a.relative_residual(&x, &b);
        assert!(res < 1e-13, "residual was {res}");
    }
}
