//! Numerically stable descriptive statistics and time-series helpers.
pub const MAX_STATISTICS_VALUES:usize=1_000_000;
pub const MAX_HISTOGRAM_BINS:usize=10_000;
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct DescriptiveStats{
    pub count:usize,
    pub sum:f64,
    pub mean:f64,
    pub minimum:f64,
    pub maximum:f64,
    pub median:f64,
    pub first_quartile:f64,
    pub third_quartile:f64,
    pub variance_population:f64,
    pub variance_sample:Option<f64>,
    pub standard_deviation:f64,
    pub standard_error:f64,
    pub skewness:Option<f64>,
    pub excess_kurtosis:Option<f64>,
}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct LinearRegression{
    pub slope:f64,
    pub intercept:f64,
    pub correlation:f64,
    pub determination:f64,
    pub standard_error:f64,
    pub observations:usize,
}
#[derive(Debug,Clone,PartialEq)]
pub struct HistogramBin{
    pub lower:f64,
    pub upper:f64,
    pub count:usize,
    pub relative_frequency:f64,
    pub cumulative_frequency:f64,
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum StatisticsError{
    Empty,
    TooManyValues,
    NonFiniteValue,
    InsufficientValues,
    LengthMismatch,
    InvalidProbability,
    InvalidBins,
    ZeroVariance,
}
impl std::fmt::Display for StatisticsError{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        f.write_str(match self{
            Self::Empty=>"statistics require at least one numeric value",
            Self::TooManyValues=>"statistics input exceeds the configured limit",
            Self::NonFiniteValue=>"statistics input contains a non-finite value",
            Self::InsufficientValues=>"statistics require more observations",
            Self::LengthMismatch=>"paired series must have equal lengths",
            Self::InvalidProbability=>"probability must be between zero and one",
            Self::InvalidBins=>"histogram bin count is invalid",
            Self::ZeroVariance=>"correlation is undefined for zero-variance data",
        })
    }
}
impl std::error::Error for StatisticsError{}
#[derive(Debug,Clone,Copy,PartialEq,Default)]
pub struct OnlineMoments{
    pub count:u64,
    pub mean:f64,
    pub m2:f64,
    pub m3:f64,
    pub m4:f64,
    pub sum:f64,
    pub minimum:f64,
    pub maximum:f64,
}
impl OnlineMoments{
    pub fn new()->Self{
        Self{
            minimum:f64::INFINITY,
            maximum:f64::NEG_INFINITY,
            ..Self::default()
        }
    }
    pub fn add(&mut self,value:f64)->Result<(),StatisticsError>{
        if !value.is_finite(){return Err(StatisticsError::NonFiniteValue);}
        if self.count>=MAX_STATISTICS_VALUES as u64{return Err(StatisticsError::TooManyValues);}
        let old_count=self.count as f64;
        self.count+=1;
        let count=self.count as f64;
        let delta=value-self.mean;
        let delta_n=delta/count;
        let delta_n2=delta_n*delta_n;
        let term=delta*delta_n*old_count;
        self.m4+=term*delta_n2*(count*count-3.0*count+3.0)
            +6.0*delta_n2*self.m2-4.0*delta_n*self.m3;
        self.m3+=term*delta_n*(count-2.0)-3.0*delta_n*self.m2;
        self.m2+=term;
        self.mean+=delta_n;
        self.sum+=value;
        self.minimum=self.minimum.min(value);
        self.maximum=self.maximum.max(value);
        if !self.mean.is_finite()||!self.m2.is_finite()||!self.m3.is_finite()
            ||!self.m4.is_finite()||!self.sum.is_finite(){
            return Err(StatisticsError::NonFiniteValue);
        }
        Ok(())
    }
    pub fn merge(&mut self,other:Self)->Result<(),StatisticsError>{
        if other.count==0{return Ok(());}
        if self.count==0{*self=other;return Ok(());}
        let combined=self.count.checked_add(other.count).ok_or(StatisticsError::TooManyValues)?;
        if combined>MAX_STATISTICS_VALUES as u64{return Err(StatisticsError::TooManyValues);}
        let a=self.count as f64;
        let b=other.count as f64;
        let n=combined as f64;
        let delta=other.mean-self.mean;
        let delta2=delta*delta;
        let delta3=delta2*delta;
        let delta4=delta2*delta2;
        let m2=self.m2+other.m2+delta2*a*b/n;
        let m3=self.m3+other.m3+delta3*a*b*(a-b)/(n*n)
            +3.0*delta*(a*other.m2-b*self.m2)/n;
        let m4=self.m4+other.m4
            +delta4*a*b*(a*a-a*b+b*b)/(n*n*n)
            +6.0*delta2*(a*a*other.m2+b*b*self.m2)/(n*n)
            +4.0*delta*(a*other.m3-b*self.m3)/n;
        self.mean+=(delta*b)/n;
        self.m2=m2;
        self.m3=m3;
        self.m4=m4;
        self.sum+=other.sum;
        self.count=combined;
        self.minimum=self.minimum.min(other.minimum);
        self.maximum=self.maximum.max(other.maximum);
        if [self.mean,self.m2,self.m3,self.m4,self.sum].iter().all(|value|value.is_finite()){
            Ok(())
        }else{Err(StatisticsError::NonFiniteValue)}
    }
    pub fn variance_population(self)->Option<f64>{
        (self.count>0).then(||self.m2/self.count as f64)
    }
    pub fn variance_sample(self)->Option<f64>{
        (self.count>1).then(||self.m2/(self.count-1) as f64)
    }
}
fn validate_values(values:&[f64])->Result<(),StatisticsError>{
    if values.is_empty(){return Err(StatisticsError::Empty);}
    if values.len()>MAX_STATISTICS_VALUES{return Err(StatisticsError::TooManyValues);}
    if values.iter().any(|value|!value.is_finite()){return Err(StatisticsError::NonFiniteValue);}
    Ok(())
}
pub fn percentile(values:&[f64],probability:f64)->Result<f64,StatisticsError>{
    validate_values(values)?;
    if !probability.is_finite()||!(0.0..=1.0).contains(&probability){return Err(StatisticsError::InvalidProbability);}
    let mut sorted=values.to_vec();
    sorted.sort_by(f64::total_cmp);
    if sorted.len()==1{return Ok(sorted[0]);}
    let position=probability*(sorted.len()-1) as f64;
    let lower=position.floor() as usize;
    let upper=position.ceil() as usize;
    let fraction=position-lower as f64;
    Ok(sorted[lower]+(sorted[upper]-sorted[lower])*fraction)
}
pub fn median(values:&[f64])->Result<f64,StatisticsError>{
    percentile(values,0.5)
}
pub fn analyze(values:&[f64])->Result<DescriptiveStats,StatisticsError>{
    validate_values(values)?;
    let mut moments=OnlineMoments::new();
    for value in values{moments.add(*value)?;}
    let variance=moments.variance_population().unwrap_or(0.0);
    let deviation=variance.sqrt();
    let count=values.len();
    let skewness=if count>=3&&moments.m2>0.0{
        Some((count as f64).sqrt()*moments.m3/moments.m2.powf(1.5))
    }else{None};
    let kurtosis=if count>=4&&moments.m2>0.0{
        Some(count as f64*moments.m4/(moments.m2*moments.m2)-3.0)
    }else{None};
    Ok(DescriptiveStats{
        count,
        sum:moments.sum,
        mean:moments.mean,
        minimum:moments.minimum,
        maximum:moments.maximum,
        median:median(values)?,
        first_quartile:percentile(values,0.25)?,
        third_quartile:percentile(values,0.75)?,
        variance_population:variance,
        variance_sample:moments.variance_sample(),
        standard_deviation:deviation,
        standard_error:if count>0{deviation/(count as f64).sqrt()}else{0.0},
        skewness,
        excess_kurtosis:kurtosis,
    })
}
pub fn covariance(x:&[f64],y:&[f64],sample:bool)->Result<f64,StatisticsError>{
    validate_values(x)?;
    validate_values(y)?;
    if x.len()!=y.len(){return Err(StatisticsError::LengthMismatch);}
    if x.len()<if sample{2}else{1}{return Err(StatisticsError::InsufficientValues);}
    let mean_x=x.iter().sum::<f64>()/x.len() as f64;
    let mean_y=y.iter().sum::<f64>()/y.len() as f64;
    let sum=x.iter().zip(y).map(|(a,b)|(a-mean_x)*(b-mean_y)).sum::<f64>();
    Ok(sum/(x.len()-usize::from(sample)) as f64)
}
pub fn correlation(x:&[f64],y:&[f64])->Result<f64,StatisticsError>{
    let cov=covariance(x,y,true)?;
    let std_x=analyze(x)?.variance_sample.ok_or(StatisticsError::InsufficientValues)?.sqrt();
    let std_y=analyze(y)?.variance_sample.ok_or(StatisticsError::InsufficientValues)?.sqrt();
    if std_x==0.0||std_y==0.0{return Err(StatisticsError::ZeroVariance);}
    Ok((cov/(std_x*std_y)).clamp(-1.0,1.0))
}
pub fn linear_regression(x:&[f64],y:&[f64])->Result<LinearRegression,StatisticsError>{
    if x.len()!=y.len(){return Err(StatisticsError::LengthMismatch);}
    if x.len()<3{return Err(StatisticsError::InsufficientValues);}
    let x_stats=analyze(x)?;
    let y_stats=analyze(y)?;
    let covariance=covariance(x,y,true)?;
    let variance=x_stats.variance_sample.ok_or(StatisticsError::InsufficientValues)?;
    if variance==0.0{return Err(StatisticsError::ZeroVariance);}
    let slope=covariance/variance;
    let intercept=y_stats.mean-slope*x_stats.mean;
    let r=correlation(x,y)?;
    let residuals=x.iter().zip(y).map(|(x,y)|{let error=y-(intercept+slope*x);error*error}).sum::<f64>();
    let standard_error=(residuals/(x.len()-2) as f64).sqrt();
    Ok(LinearRegression{slope,intercept,correlation:r,determination:r*r,standard_error,observations:x.len()})
}
pub fn histogram(values:&[f64],bins:usize)->Result<Vec<HistogramBin>,StatisticsError>{
    validate_values(values)?;
    if bins==0||bins>MAX_HISTOGRAM_BINS{return Err(StatisticsError::InvalidBins);}
    let stats=analyze(values)?;
    let width=(stats.maximum-stats.minimum)/bins as f64;
    let width=if width==0.0{1.0}else{width};
    let mut counts=vec![0usize;bins];
    for value in values{
        let index=(((value-stats.minimum)/width).floor() as usize).min(bins-1);
        counts[index]+=1;
    }
    let mut cumulative=0usize;
    Ok(counts.into_iter().enumerate().map(|(index,count)|{
        cumulative+=count;
        HistogramBin{
            lower:stats.minimum+index as f64*width,
            upper:stats.minimum+(index+1) as f64*width,
            count,
            relative_frequency:count as f64/values.len() as f64,
            cumulative_frequency:cumulative as f64/values.len() as f64,
        }
    }).collect())
}
pub fn moving_average(values:&[f64],window:usize)->Result<Vec<f64>,StatisticsError>{
    validate_values(values)?;
    if window==0||window>values.len(){return Err(StatisticsError::InvalidBins);}
    let mut output=Vec::with_capacity(values.len()-window+1);
    let mut sum=values[..window].iter().sum::<f64>();
    output.push(sum/window as f64);
    for index in window..values.len(){
        sum+=values[index]-values[index-window];
        output.push(sum/window as f64);
    }
    Ok(output)
}
pub fn exponential_moving_average(values:&[f64],alpha:f64)->Result<Vec<f64>,StatisticsError>{
    validate_values(values)?;
    if !alpha.is_finite()||!(0.0..=1.0).contains(&alpha)||alpha==0.0{
        return Err(StatisticsError::InvalidProbability);
    }
    let mut output=Vec::with_capacity(values.len());
    let mut current=values[0];
    output.push(current);
    for value in &values[1..]{
        current=alpha*value+(1.0-alpha)*current;
        output.push(current);
    }
    Ok(output)
}
pub fn rank(values:&[f64],value:f64,descending:bool)->Result<usize,StatisticsError>{
    validate_values(values)?;
    if !value.is_finite(){return Err(StatisticsError::NonFiniteValue);}
    let count=values.iter().filter(|candidate|{
        if descending{**candidate>value}else{**candidate<value}
    }).count();
    Ok(count+1)
}
pub fn z_scores(values:&[f64])->Result<Vec<f64>,StatisticsError>{
    let stats=analyze(values)?;
    if stats.standard_deviation==0.0{return Err(StatisticsError::ZeroVariance);}
    Ok(values.iter().map(|value|(value-stats.mean)/stats.standard_deviation).collect())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn online_moments_track_mean_and_variance(){
        let mut moments=OnlineMoments::new();
        for value in [1.0,2.0,3.0,4.0]{moments.add(value).unwrap();}
        assert_eq!(moments.count,4);
        assert_eq!(moments.mean,2.5);
        assert_eq!(moments.variance_population(),Some(1.25));
        assert_eq!(moments.variance_sample(),Some(5.0/3.0));
    }
    #[test]
    fn online_moments_merge_independent_batches(){
        let mut first=OnlineMoments::new();
        let mut second=OnlineMoments::new();
        for value in [1.0,2.0]{first.add(value).unwrap();}
        for value in [3.0,4.0]{second.add(value).unwrap();}
        first.merge(second).unwrap();
        assert_eq!(first.mean,2.5);
        assert_eq!(first.variance_population(),Some(1.25));
    }
    #[test]
    fn rejects_empty_non_finite_and_oversized_samples(){
        assert_eq!(analyze(&[]),Err(StatisticsError::Empty));
        assert_eq!(analyze(&[1.0,f64::NAN]),Err(StatisticsError::NonFiniteValue));
        assert_eq!(validate_values(&vec![1.0;MAX_STATISTICS_VALUES+1]),Err(StatisticsError::TooManyValues));
    }
    #[test]
    fn percentile_interpolates_between_sorted_values(){
        assert_eq!(percentile(&[1.0,2.0,3.0,4.0],0.25).unwrap(),1.75);
        assert_eq!(median(&[1.0,2.0,3.0,4.0]).unwrap(),2.5);
    }
    #[test]
    fn descriptive_statistics_include_quartiles_and_moments(){
        let stats=analyze(&[1.0,2.0,3.0,4.0,5.0]).unwrap();
        assert_eq!(stats.mean,3.0);
        assert_eq!(stats.minimum,1.0);
        assert_eq!(stats.maximum,5.0);
        assert_eq!(stats.first_quartile,2.0);
        assert_eq!(stats.third_quartile,4.0);
        assert!(stats.variance_sample.is_some());
    }
    #[test]
    fn covariance_and_correlation_detect_linear_relationships(){
        let x=[1.0,2.0,3.0,4.0];
        let y=[2.0,4.0,6.0,8.0];
        assert_eq!(correlation(&x,&y).unwrap(),1.0);
        assert!(covariance(&x,&y,true).unwrap()>0.0);
    }
    #[test]
    fn correlation_rejects_zero_variance(){
        assert_eq!(correlation(&[1.0,1.0,1.0],&[1.0,2.0,3.0]),Err(StatisticsError::ZeroVariance));
    }
    #[test]
    fn linear_regression_recovers_slope_and_intercept(){
        let model=linear_regression(&[1.0,2.0,3.0,4.0],&[3.0,5.0,7.0,9.0]).unwrap();
        assert!((model.slope-2.0).abs()<1e-12);
        assert!((model.intercept-1.0).abs()<1e-12);
        assert!((model.determination-1.0).abs()<1e-12);
    }
    #[test]
    fn histogram_bins_cover_minimum_and_maximum(){
        let bins=histogram(&[1.0,2.0,3.0,4.0],3).unwrap();
        assert_eq!(bins.iter().map(|bin|bin.count).sum::<usize>(),4);
        assert_eq!(bins.last().unwrap().cumulative_frequency,1.0);
    }
    #[test]
    fn moving_average_uses_a_sliding_window(){
        assert_eq!(moving_average(&[1.0,2.0,3.0,4.0],2).unwrap(),vec![1.5,2.5,3.5]);
    }
    #[test]
    fn exponential_moving_average_is_deterministic(){
        assert_eq!(exponential_moving_average(&[10.0,20.0,30.0],0.5).unwrap(),vec![10.0,15.0,22.5]);
    }
    #[test]
    fn ranks_respect_direction_and_ties(){
        assert_eq!(rank(&[1.0,2.0,3.0,3.0],3.0,true).unwrap(),1);
        assert_eq!(rank(&[1.0,2.0,3.0,3.0],2.0,false).unwrap(),2);
    }
    #[test]
    fn z_scores_are_centered(){
        let values=z_scores(&[1.0,2.0,3.0]).unwrap();
        assert!(values.iter().sum::<f64>().abs()<1e-12);
    }
}
