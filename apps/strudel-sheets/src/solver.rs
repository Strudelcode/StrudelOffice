//! Bounded dense linear algebra and primal simplex optimization.
pub const MAX_MATRIX_DIMENSION:usize=512;
pub const MAX_MATRIX_ELEMENTS:usize=1_000_000;
pub const MAX_SIMPLEX_ITERATIONS:usize=100_000;
#[derive(Debug,Clone,PartialEq)]
pub struct Matrix{pub rows:usize,pub columns:usize,pub values:Vec<f64>}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum SolverError{
    InvalidDimensions,
    MatrixTooLarge,
    NonFiniteValue,
    SingularMatrix,
    LengthMismatch,
    InvalidTolerance,
    InvalidProgram,
    Infeasible,
    Unbounded,
    IterationLimit,
}
impl std::fmt::Display for SolverError{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        f.write_str(match self{
            Self::InvalidDimensions=>"matrix dimensions are invalid",
            Self::MatrixTooLarge=>"matrix exceeds the configured element limit",
            Self::NonFiniteValue=>"matrix contains a non-finite value",
            Self::SingularMatrix=>"matrix is singular",
            Self::LengthMismatch=>"vector length does not match matrix dimensions",
            Self::InvalidTolerance=>"solver tolerance is invalid",
            Self::InvalidProgram=>"linear optimization model is invalid",
            Self::Infeasible=>"linear optimization model is infeasible",
            Self::Unbounded=>"linear optimization objective is unbounded",
            Self::IterationLimit=>"solver reached its iteration limit",
        })
    }
}
impl std::error::Error for SolverError{}
impl Matrix{
    pub fn new(rows:usize,columns:usize,values:Vec<f64>)->Result<Self,SolverError>{
        if rows==0||columns==0||rows>MAX_MATRIX_DIMENSION||columns>MAX_MATRIX_DIMENSION
            ||rows.checked_mul(columns)!=Some(values.len()){
            return Err(SolverError::InvalidDimensions);
        }
        if values.len()>MAX_MATRIX_ELEMENTS{return Err(SolverError::MatrixTooLarge);}
        if values.iter().any(|value|!value.is_finite()){return Err(SolverError::NonFiniteValue);}
        Ok(Self{rows,columns,values})
    }
    pub fn zeros(rows:usize,columns:usize)->Result<Self,SolverError>{
        let elements=rows.checked_mul(columns).ok_or(SolverError::MatrixTooLarge)?;
        if elements>MAX_MATRIX_ELEMENTS{return Err(SolverError::MatrixTooLarge);}
        Self::new(rows,columns,vec![0.0;elements])
    }
    pub fn identity(size:usize)->Result<Self,SolverError>{
        let mut matrix=Self::zeros(size,size)?;
        for index in 0..size{matrix[(index,index)]=1.0;}
        Ok(matrix)
    }
    pub fn transpose(&self)->Result<Self,SolverError>{
        let mut output=Self::zeros(self.columns,self.rows)?;
        for row in 0..self.rows{for column in 0..self.columns{output[(column,row)]=self[(row,column)];}}
        Ok(output)
    }
    pub fn multiply(&self,other:&Self)->Result<Self,SolverError>{
        if self.columns!=other.rows{return Err(SolverError::InvalidDimensions);}
        let mut output=Self::zeros(self.rows,other.columns)?;
        for row in 0..self.rows{
            for pivot in 0..self.columns{
                let left=self[(row,pivot)];
                for column in 0..other.columns{output[(row,column)]+=left*other[(pivot,column)];}
            }
        }
        if output.values.iter().any(|value|!value.is_finite()){return Err(SolverError::NonFiniteValue);}
        Ok(output)
    }
    pub fn multiply_vector(&self,vector:&[f64])->Result<Vec<f64>,SolverError>{
        if vector.len()!=self.columns{return Err(SolverError::LengthMismatch);}
        if vector.iter().any(|value|!value.is_finite()){return Err(SolverError::NonFiniteValue);}
        let mut output=vec![0.0;self.rows];
        for row in 0..self.rows{
            output[row]=(0..self.columns).map(|column|self[(row,column)]*vector[column]).sum();
        }
        if output.iter().any(|value|!value.is_finite()){return Err(SolverError::NonFiniteValue);}
        Ok(output)
    }
    pub fn determinant(&self,tolerance:f64)->Result<f64,SolverError>{
        if self.rows!=self.columns{return Err(SolverError::InvalidDimensions);}
        validate_tolerance(tolerance)?;
        let mut matrix=self.clone();let mut determinant=1.0;let mut sign=1.0;
        for column in 0..matrix.columns{
            let pivot=(column..matrix.rows).max_by(|a,b|matrix[(*a,column)].abs().total_cmp(&matrix[(*b,column)].abs())).unwrap();
            let pivot_value=matrix[(pivot,column)];
            if pivot_value.abs()<=tolerance{return Ok(0.0);}
            if pivot!=column{
                for index in 0..matrix.columns{let temporary=matrix[(column,index)];matrix[(column,index)]=matrix[(pivot,index)];matrix[(pivot,index)]=temporary;}
                sign=-sign;
            }
            let diagonal=matrix[(column,column)];determinant*=diagonal;
            for row in column+1..matrix.rows{
                let factor=matrix[(row,column)]/diagonal;
                for index in column+1..matrix.columns{matrix[(row,index)]-=factor*matrix[(column,index)];}
            }
        }
        let result=determinant*sign;
        if result.is_finite(){Ok(result)}else{Err(SolverError::NonFiniteValue)}
    }
    pub fn inverse(&self,tolerance:f64)->Result<Self,SolverError>{
        if self.rows!=self.columns{return Err(SolverError::InvalidDimensions);}
        validate_tolerance(tolerance)?;
        let size=self.rows;let mut left=self.clone();let mut right=Self::identity(size)?;
        for column in 0..size{
            let pivot=(column..size).max_by(|a,b|left[(*a,column)].abs().total_cmp(&left[(*b,column)].abs())).unwrap();
            if left[(pivot,column)].abs()<=tolerance{return Err(SolverError::SingularMatrix);}
            if pivot!=column{
                for index in 0..size{
                    let temporary=left[(column,index)];left[(column,index)]=left[(pivot,index)];left[(pivot,index)]=temporary;
                    let temporary=right[(column,index)];right[(column,index)]=right[(pivot,index)];right[(pivot,index)]=temporary;
                }
            }
            let divisor=left[(column,column)];
            for index in 0..size{left[(column,index)]/=divisor;right[(column,index)]/=divisor;}
            for row in 0..size{
                if row==column{continue;}
                let factor=left[(row,column)];
                for index in 0..size{
                    left[(row,index)]-=factor*left[(column,index)];
                    right[(row,index)]-=factor*right[(column,index)];
                }
            }
        }
        if right.values.iter().all(|value|value.is_finite()){Ok(right)}else{Err(SolverError::NonFiniteValue)}
    }
    pub fn solve(&self,right_hand_side:&[f64],tolerance:f64)->Result<Vec<f64>,SolverError>{
        if self.rows!=self.columns||right_hand_side.len()!=self.rows{return Err(SolverError::LengthMismatch);}
        validate_tolerance(tolerance)?;
        if right_hand_side.iter().any(|value|!value.is_finite()){return Err(SolverError::NonFiniteValue);}
        let size=self.rows;let mut matrix=self.clone();let mut rhs=right_hand_side.to_vec();
        for column in 0..size{
            let pivot=(column..size).max_by(|a,b|matrix[(*a,column)].abs().total_cmp(&matrix[(*b,column)].abs())).unwrap();
            if matrix[(pivot,column)].abs()<=tolerance{return Err(SolverError::SingularMatrix);}
            if pivot!=column{
                for index in column..size{let temporary=matrix[(column,index)];matrix[(column,index)]=matrix[(pivot,index)];matrix[(pivot,index)]=temporary;}
                rhs.swap(column,pivot);
            }
            for row in column+1..size{
                let factor=matrix[(row,column)]/matrix[(column,column)];
                matrix[(row,column)]=0.0;
                for index in column+1..size{matrix[(row,index)]-=factor*matrix[(column,index)];}
                rhs[row]-=factor*rhs[column];
            }
        }
        let mut solution=vec![0.0;size];
        for row in (0..size).rev(){
            let remainder=(row+1..size).map(|column|matrix[(row,column)]*solution[column]).sum::<f64>();
            solution[row]=(rhs[row]-remainder)/matrix[(row,row)];
        }
        if solution.iter().all(|value|value.is_finite()){Ok(solution)}else{Err(SolverError::NonFiniteValue)}
    }
    pub fn least_squares(&self,observations:&[f64],tolerance:f64)->Result<Vec<f64>,SolverError>{
        if observations.len()!=self.rows||self.rows<self.columns{return Err(SolverError::LengthMismatch);}
        validate_tolerance(tolerance)?;
        if observations.iter().any(|value|!value.is_finite()){return Err(SolverError::NonFiniteValue);}
        let mut q=Self::zeros(self.rows,self.columns)?;
        let mut r=Self::zeros(self.columns,self.columns)?;
        for column in 0..self.columns{
            let mut vector=(0..self.rows).map(|row|self[(row,column)]).collect::<Vec<_>>();
            for previous in 0..column{
                let projection=(0..self.rows).map(|row|q[(row,previous)]*vector[row]).sum::<f64>();
                r[(previous,column)]=projection;
                for row in 0..self.rows{vector[row]-=projection*q[(row,previous)];}
            }
            let norm=vector.iter().map(|value|value*value).sum::<f64>().sqrt();
            if norm<=tolerance{return Err(SolverError::SingularMatrix);}
            r[(column,column)]=norm;
            for row in 0..self.rows{q[(row,column)]=vector[row]/norm;}
        }
        let projected=(0..self.columns).map(|column|{
            (0..self.rows).map(|row|q[(row,column)]*observations[row]).sum::<f64>()
        }).collect::<Vec<_>>();
        r.solve(&projected,tolerance)
    }
}
impl std::ops::Index<(usize,usize)> for Matrix{
    type Output=f64;
    fn index(&self,index:(usize,usize))->&Self::Output{&self.values[index.0*self.columns+index.1]}
}
impl std::ops::IndexMut<(usize,usize)> for Matrix{
    fn index_mut(&mut self,index:(usize,usize))->&mut Self::Output{&mut self.values[index.0*self.columns+index.1]}
}
fn validate_tolerance(tolerance:f64)->Result<(),SolverError>{
    if !tolerance.is_finite()||!(1e-14..=1.0).contains(&tolerance){Err(SolverError::InvalidTolerance)}else{Ok(())}
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum OptimizationSense{Maximize,Minimize}
#[derive(Debug,Clone,PartialEq)]
pub struct LinearConstraint{pub coefficients:Vec<f64>,pub bound:f64}
#[derive(Debug,Clone,PartialEq)]
pub struct LinearProgram{
    pub objective:Vec<f64>,
    pub constraints:Vec<LinearConstraint>,
    pub sense:OptimizationSense,
}
#[derive(Debug,Clone,PartialEq)]
pub struct SimplexResult{
    pub variables:Vec<f64>,
    pub objective_value:f64,
    pub iterations:usize,
    pub binding_constraints:Vec<usize>,
}
impl LinearProgram{
    pub fn validate(&self)->Result<(),SolverError>{
        let variables=self.objective.len();
        if variables==0||variables>MAX_MATRIX_DIMENSION||self.constraints.is_empty()
            ||self.constraints.len()>MAX_MATRIX_DIMENSION
            ||self.objective.iter().any(|value|!value.is_finite()){
            return Err(SolverError::InvalidProgram);
        }
        for constraint in &self.constraints{
            if constraint.coefficients.len()!=variables||!constraint.bound.is_finite()
                ||constraint.bound<0.0||constraint.coefficients.iter().any(|value|!value.is_finite()){
                return Err(SolverError::InvalidProgram);
            }
        }
        Ok(())
    }
    pub fn solve(&self,tolerance:f64)->Result<SimplexResult,SolverError>{
        self.validate()?;validate_tolerance(tolerance)?;
        let rows=self.constraints.len();let variables=self.objective.len();
        let columns=variables+rows+1;
        if (rows+1).saturating_mul(columns)>MAX_MATRIX_ELEMENTS{return Err(SolverError::MatrixTooLarge);}
        let mut tableau=Matrix::zeros(rows+1,columns)?;
        let mut basis=vec![0usize;rows];
        for row in 0..rows{
            for column in 0..variables{tableau[(row,column)]=self.constraints[row].coefficients[column];}
            tableau[(row,variables+row)]=1.0;
            tableau[(row,columns-1)]=self.constraints[row].bound;
            basis[row]=variables+row;
        }
        let sign=if self.sense==OptimizationSense::Maximize{-1.0}else{1.0};
        for column in 0..variables{tableau[(rows,column)]=sign*self.objective[column];}
        let mut iterations=0usize;
        loop{
            let entering=(0..columns-1).find(|column|tableau[(rows,*column)] < -tolerance);
            let Some(entering)=entering else{break;};
            iterations+=1;if iterations>MAX_SIMPLEX_ITERATIONS{return Err(SolverError::IterationLimit);}
            let mut leaving:Option<(usize,f64)>=None;
            for row in 0..rows{
                let coefficient=tableau[(row,entering)];
                if coefficient<=tolerance{continue;}
                let ratio=tableau[(row,columns-1)]/coefficient;
                if leaving.is_none_or(|(best_row,best_ratio)|ratio<best_ratio-tolerance||(ratio-best_ratio).abs()<=tolerance&&basis[row]<basis[best_row]){
                    leaving=Some((row,ratio));
                }
            }
            let Some((pivot_row,_))=leaving else{return Err(SolverError::Unbounded);};
            pivot(&mut tableau,pivot_row,entering,tolerance)?;
            basis[pivot_row]=entering;
        }
        let mut solution=vec![0.0;variables];
        for row in 0..rows{if basis[row]<variables{solution[basis[row]]=tableau[(row,columns-1)];}}
        let objective_value=self.objective.iter().zip(&solution).map(|(coefficient,value)|coefficient*value).sum::<f64>();
        if !objective_value.is_finite()||solution.iter().any(|value|!value.is_finite()){return Err(SolverError::NonFiniteValue);}
        let binding_constraints=self.constraints.iter().enumerate().filter_map(|(index,constraint)|{
            let value=constraint.coefficients.iter().zip(&solution).map(|(a,b)|a*b).sum::<f64>();
            ((value-constraint.bound).abs()<=tolerance*10.0).then_some(index)
        }).collect();
        Ok(SimplexResult{variables:solution,objective_value,iterations,binding_constraints})
    }
}
fn pivot(tableau:&mut Matrix,row:usize,column:usize,tolerance:f64)->Result<(),SolverError>{
    let divisor=tableau[(row,column)];
    if divisor.abs()<=tolerance{return Err(SolverError::SingularMatrix);}
    for index in 0..tableau.columns{tableau[(row,index)]/=divisor;}
    for other in 0..tableau.rows{
        if other==row{continue;}
        let factor=tableau[(other,column)];
        if factor.abs()<=tolerance{continue;}
        for index in 0..tableau.columns{tableau[(other,index)]-=factor*tableau[(row,index)];}
    }
    if tableau.values.iter().all(|value|value.is_finite()){Ok(())}else{Err(SolverError::NonFiniteValue)}
}
#[cfg(test)]
mod tests{
    use super::*;
    fn matrix()->Matrix{Matrix::new(3,3,vec![3.0,2.0,-1.0,2.0,-2.0,4.0,-1.0,0.5,-1.0]).unwrap()}
    #[test]fn matrix_transpose_and_multiplication_are_consistent(){
        let a=Matrix::new(2,3,vec![1.0,2.0,3.0,4.0,5.0,6.0]).unwrap();
        let transposed=a.transpose().unwrap();
        assert_eq!(transposed.rows,3);assert_eq!(transposed.columns,2);
        assert_eq!(a.multiply(&transposed).unwrap().values,vec![14.0,32.0,32.0,77.0]);
    }
    #[test]fn gaussian_elimination_solves_a_linear_system(){
        let solution=matrix().solve(&[1.0,-2.0,0.0],1e-10).unwrap();
        assert!((solution[0]-1.0).abs()<1e-9);
        assert!((solution[1]+2.0).abs()<1e-9);
        assert!((solution[2]+2.0).abs()<1e-9);
    }
    #[test]fn matrix_inverse_multiplies_to_identity(){
        let matrix=Matrix::new(2,2,vec![4.0,7.0,2.0,6.0]).unwrap();
        let product=matrix.multiply(&matrix.inverse(1e-12).unwrap()).unwrap();
        assert!((product[(0,0)]-1.0).abs()<1e-10);
        assert!(product[(0,1)].abs()<1e-10);
    }
    #[test]fn determinant_uses_pivoting(){
        let matrix=Matrix::new(2,2,vec![0.0,1.0,2.0,3.0]).unwrap();
        assert_eq!(matrix.determinant(1e-12).unwrap(),-2.0);
    }
    #[test]fn singular_matrices_are_detected(){
        let matrix=Matrix::new(2,2,vec![1.0,2.0,2.0,4.0]).unwrap();
        assert_eq!(matrix.inverse(1e-12),Err(SolverError::SingularMatrix));
    }
    #[test]fn rejects_invalid_dimensions_and_non_finite_values(){
        assert_eq!(Matrix::new(2,2,vec![1.0]),Err(SolverError::InvalidDimensions));
        assert_eq!(Matrix::new(1,1,vec![f64::NAN]),Err(SolverError::NonFiniteValue));
    }
    #[test]fn least_squares_fits_overdetermined_data(){
        let matrix=Matrix::new(4,2,vec![1.0,1.0,1.0,2.0,1.0,3.0,1.0,4.0]).unwrap();
        let coefficients=matrix.least_squares(&[3.0,5.0,7.0,9.0],1e-12).unwrap();
        assert!((coefficients[0]-1.0).abs()<1e-9);
        assert!((coefficients[1]-2.0).abs()<1e-9);
    }
    #[test]fn simplex_solves_a_bounded_maximization_problem(){
        let program=LinearProgram{
            objective:vec![3.0,2.0],
            constraints:vec![
                LinearConstraint{coefficients:vec![1.0,1.0],bound:4.0},
                LinearConstraint{coefficients:vec![1.0,0.0],bound:2.0},
                LinearConstraint{coefficients:vec![0.0,1.0],bound:3.0},
            ],
            sense:OptimizationSense::Maximize,
        };
        let result=program.solve(1e-9).unwrap();
        assert!((result.variables[0]-2.0).abs()<1e-8);
        assert!((result.variables[1]-2.0).abs()<1e-8);
        assert!((result.objective_value-10.0).abs()<1e-8);
    }
    #[test]fn simplex_supports_minimization(){
        let program=LinearProgram{
            objective:vec![1.0,1.0],
            constraints:vec![
                LinearConstraint{coefficients:vec![1.0,0.0],bound:5.0},
                LinearConstraint{coefficients:vec![0.0,1.0],bound:4.0},
            ],
            sense:OptimizationSense::Minimize,
        };
        let result=program.solve(1e-9).unwrap();
        assert_eq!(result.objective_value,0.0);
    }
    #[test]fn simplex_detects_unbounded_objectives(){
        let program=LinearProgram{objective:vec![1.0],constraints:vec![LinearConstraint{coefficients:vec![-1.0],bound:1.0}],sense:OptimizationSense::Maximize};
        assert_eq!(program.solve(1e-9),Err(SolverError::Unbounded));
    }
    #[test]fn simplex_rejects_negative_rhs_and_invalid_models(){
        let program=LinearProgram{objective:vec![1.0],constraints:vec![LinearConstraint{coefficients:vec![1.0],bound:-1.0}],sense:OptimizationSense::Maximize};
        assert_eq!(program.solve(1e-9),Err(SolverError::InvalidProgram));
    }
    #[test]fn reports_binding_constraints(){
        let program=LinearProgram{objective:vec![1.0],constraints:vec![LinearConstraint{coefficients:vec![1.0],bound:5.0}],sense:OptimizationSense::Maximize};
        assert_eq!(program.solve(1e-9).unwrap().binding_constraints,vec![0]);
    }
}