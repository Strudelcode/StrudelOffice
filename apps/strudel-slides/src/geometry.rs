//! Vector geometry, affine transforms, shape construction and smart alignment guides.
pub const MAX_PATH_COMMANDS:usize=100_000;
pub const MAX_FLATTENED_POINTS:usize=200_000;
pub const MAX_POLYGON_POINTS:usize=512;
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Point{pub x:f32,pub y:f32}
impl Point{
    pub fn new(x:f32,y:f32)->Self{Self{x,y}}
    pub fn distance(self,other:Self)->f32{((self.x-other.x).powi(2)+(self.y-other.y).powi(2)).sqrt()}
    pub fn lerp(self,other:Self,t:f32)->Self{Self{x:self.x+(other.x-self.x)*t,y:self.y+(other.y-self.y)*t}}
}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Bounds{pub x:f32,pub y:f32,pub width:f32,pub height:f32}
impl Bounds{
    pub fn right(self)->f32{self.x+self.width}
    pub fn bottom(self)->f32{self.y+self.height}
    pub fn center(self)->Point{Point{x:self.x+self.width/2.0,y:self.y+self.height/2.0}}
    pub fn contains(self,point:Point)->bool{point.x>=self.x&&point.x<=self.right()&&point.y>=self.y&&point.y<=self.bottom()}
    pub fn intersects(self,other:Self)->bool{self.x<other.right()&&self.right()>other.x&&self.y<other.bottom()&&self.bottom()>other.y}
    pub fn validate(self)->Result<Self,GeometryError>{
        if [self.x,self.y,self.width,self.height].iter().any(|value|!value.is_finite())||self.width<0.0||self.height<0.0{Err(GeometryError::InvalidBounds)}else{Ok(self)}
    }
    pub fn union(self,other:Self)->Self{
        let x=self.x.min(other.x);let y=self.y.min(other.y);
        let right=self.right().max(other.right());let bottom=self.bottom().max(other.bottom());
        Self{x,y,width:right-x,height:bottom-y}
    }
    pub fn inflate(self,amount:f32)->Self{Self{x:self.x-amount,y:self.y-amount,width:self.width+amount*2.0,height:self.height+amount*2.0}}
}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct AffineTransform{pub m11:f32,pub m12:f32,pub m21:f32,pub m22:f32,pub tx:f32,pub ty:f32}
impl Default for AffineTransform{fn default()->Self{Self::IDENTITY}}
impl AffineTransform{
    pub const IDENTITY:Self=Self{m11:1.0,m12:0.0,m21:0.0,m22:1.0,tx:0.0,ty:0.0};
    pub fn translation(x:f32,y:f32)->Self{Self{tx:x,ty:y,..Self::IDENTITY}}
    pub fn scale(x:f32,y:f32)->Self{Self{m11:x,m22:y,..Self::IDENTITY}}
    pub fn rotation(radians:f32)->Result<Self,GeometryError>{
        if !radians.is_finite(){return Err(GeometryError::InvalidTransform);}
        let cosine=radians.cos();let sine=radians.sin();
        Ok(Self{m11:cosine,m12:-sine,m21:sine,m22:cosine,tx:0.0,ty:0.0})
    }
    pub fn around(center:Point,transform:Self)->Self{
        Self::translation(center.x,center.y)
            .multiply(transform)
            .multiply(Self::translation(-center.x,-center.y))
    }
    pub fn multiply(self,other:Self)->Self{
        Self{
            m11:self.m11*other.m11+self.m12*other.m21,
            m12:self.m11*other.m12+self.m12*other.m22,
            m21:self.m21*other.m11+self.m22*other.m21,
            m22:self.m21*other.m12+self.m22*other.m22,
            tx:self.m11*other.tx+self.m12*other.ty+self.tx,
            ty:self.m21*other.tx+self.m22*other.ty+self.ty,
        }
    }
    pub fn apply(self,point:Point)->Point{
        Point{x:self.m11*point.x+self.m12*point.y+self.tx,y:self.m21*point.x+self.m22*point.y+self.ty}
    }
    pub fn determinant(self)->f32{self.m11*self.m22-self.m12*self.m21}
    pub fn inverse(self)->Result<Self,GeometryError>{
        let determinant=self.determinant();
        if !determinant.is_finite()||determinant.abs()<1e-8{return Err(GeometryError::SingularTransform);}
        let inverse=1.0/determinant;
        let m11=self.m22*inverse;let m12=-self.m12*inverse;
        let m21=-self.m21*inverse;let m22=self.m11*inverse;
        let tx=-(m11*self.tx+m12*self.ty);let ty=-(m21*self.tx+m22*self.ty);
        Ok(Self{m11,m12,m21,m22,tx,ty})
    }
    pub fn apply_bounds(self,bounds:Bounds)->Bounds{
        let points=[
            self.apply(Point{x:bounds.x,y:bounds.y}),
            self.apply(Point{x:bounds.right(),y:bounds.y}),
            self.apply(Point{x:bounds.right(),y:bounds.bottom()}),
            self.apply(Point{x:bounds.x,y:bounds.bottom()}),
        ];
        bounds_of(&points)
    }
    pub fn validate(self)->Result<Self,GeometryError>{
        if [self.m11,self.m12,self.m21,self.m22,self.tx,self.ty].iter().all(|value|value.is_finite()){Ok(self)}else{Err(GeometryError::InvalidTransform)}
    }
}
#[derive(Debug,Clone,Copy,PartialEq)]
pub enum PathCommand{MoveTo(Point),LineTo(Point),QuadraticTo{control:Point,to:Point},CubicTo{control1:Point,control2:Point,to:Point},Close}
#[derive(Debug,Clone,PartialEq,Default)]
pub struct VectorPath{pub commands:Vec<PathCommand>}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum GeometryError{InvalidBounds,InvalidTransform,SingularTransform,InvalidPath,TooManyCommands,TooManyPoints,InvalidTolerance,InvalidShape}
impl std::fmt::Display for GeometryError{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        f.write_str(match self{
            Self::InvalidBounds=>"geometry bounds are invalid",Self::InvalidTransform=>"affine transform is invalid",
            Self::SingularTransform=>"affine transform cannot be inverted",Self::InvalidPath=>"vector path is invalid",
            Self::TooManyCommands=>"vector path contains too many commands",Self::TooManyPoints=>"flattened path contains too many points",
            Self::InvalidTolerance=>"curve flattening tolerance is invalid",Self::InvalidShape=>"shape parameters are invalid",
        })
    }
}
impl std::error::Error for GeometryError{}
fn finite(point:Point)->bool{point.x.is_finite()&&point.y.is_finite()}
fn bounds_of(points:&[Point])->Bounds{
    let mut min_x=f32::INFINITY;let mut min_y=f32::INFINITY;let mut max_x=f32::NEG_INFINITY;let mut max_y=f32::NEG_INFINITY;
    for point in points{min_x=min_x.min(point.x);min_y=min_y.min(point.y);max_x=max_x.max(point.x);max_y=max_y.max(point.y);}
    Bounds{x:min_x,y:min_y,width:(max_x-min_x).max(0.0),height:(max_y-min_y).max(0.0)}
}
impl VectorPath{
    pub fn new()->Self{Self::default()}
    pub fn move_to(&mut self,point:Point)->Result<(),GeometryError>{self.push(PathCommand::MoveTo(point))}
    pub fn line_to(&mut self,point:Point)->Result<(),GeometryError>{self.push(PathCommand::LineTo(point))}
    pub fn quadratic_to(&mut self,control:Point,to:Point)->Result<(),GeometryError>{self.push(PathCommand::QuadraticTo{control,to})}
    pub fn cubic_to(&mut self,control1:Point,control2:Point,to:Point)->Result<(),GeometryError>{self.push(PathCommand::CubicTo{control1,control2,to})}
    pub fn close(&mut self)->Result<(),GeometryError>{self.push(PathCommand::Close)}
    fn push(&mut self,command:PathCommand)->Result<(),GeometryError>{
        if self.commands.len()>=MAX_PATH_COMMANDS{return Err(GeometryError::TooManyCommands);}
        let valid=match command{
            PathCommand::MoveTo(point)|PathCommand::LineTo(point)=>finite(point),
            PathCommand::QuadraticTo{control,to}=>finite(control)&&finite(to),
            PathCommand::CubicTo{control1,control2,to}=>finite(control1)&&finite(control2)&&finite(to),
            PathCommand::Close=>true,
        };
        if !valid{return Err(GeometryError::InvalidPath);}
        if !matches!(command,PathCommand::MoveTo(_))&&!self.commands.iter().any(|item|matches!(item,PathCommand::MoveTo(_))){return Err(GeometryError::InvalidPath);}
        self.commands.push(command);Ok(())
    }
    pub fn validate(&self)->Result<(),GeometryError>{
        if self.commands.len()>MAX_PATH_COMMANDS{return Err(GeometryError::TooManyCommands);}
        let mut has_current=false;
        for command in &self.commands{
            match command{
                PathCommand::MoveTo(point)=>{if !finite(*point){return Err(GeometryError::InvalidPath);}has_current=true;},
                PathCommand::LineTo(point)=>if !has_current||!finite(*point){return Err(GeometryError::InvalidPath);},
                PathCommand::QuadraticTo{control,to}=>if !has_current||!finite(*control)||!finite(*to){return Err(GeometryError::InvalidPath);},
                PathCommand::CubicTo{control1,control2,to}=>if !has_current||!finite(*control1)||!finite(*control2)||!finite(*to){return Err(GeometryError::InvalidPath);},
                PathCommand::Close=>if !has_current{return Err(GeometryError::InvalidPath);},
            }
        }
        Ok(())
    }
    pub fn flatten(&self,tolerance:f32)->Result<Vec<Vec<Point>>,GeometryError>{
        self.validate()?;
        if !tolerance.is_finite()||!(0.05..=100.0).contains(&tolerance){return Err(GeometryError::InvalidTolerance);}
        let mut paths:Vec<Vec<Point>>=Vec::new();
        let mut current:Option<Point>=None;
        let mut origin:Option<Point>=None;
        let mut total=0usize;
        for command in &self.commands{
            match *command{
                PathCommand::MoveTo(point)=>{
                    paths.push(vec![point]);current=Some(point);origin=Some(point);total+=1;
                },
                PathCommand::LineTo(point)=>{
                    let path=paths.last_mut().ok_or(GeometryError::InvalidPath)?;
                    path.push(point);current=Some(point);total+=1;
                },
                PathCommand::QuadraticTo{control,to}=>{
                    let start=current.ok_or(GeometryError::InvalidPath)?;
                    let estimate=start.distance(control)+control.distance(to);
                    let steps=((estimate/tolerance).ceil() as usize).clamp(2,128);
                    let path=paths.last_mut().ok_or(GeometryError::InvalidPath)?;
                    for step in 1..=steps{
                        let t=step as f32/steps as f32;let one=1.0-t;
                        let point=Point{
                            x:one*one*start.x+2.0*one*t*control.x+t*t*to.x,
                            y:one*one*start.y+2.0*one*t*control.y+t*t*to.y,
                        };
                        path.push(point);
                    }
                    current=Some(to);total+=steps;
                },
                PathCommand::CubicTo{control1,control2,to}=>{
                    let start=current.ok_or(GeometryError::InvalidPath)?;
                    let estimate=start.distance(control1)+control1.distance(control2)+control2.distance(to);
                    let steps=((estimate/tolerance).ceil() as usize).clamp(3,128);
                    let path=paths.last_mut().ok_or(GeometryError::InvalidPath)?;
                    for step in 1..=steps{
                        let t=step as f32/steps as f32;let one=1.0-t;
                        let point=Point{
                            x:one.powi(3)*start.x+3.0*one.powi(2)*t*control1.x+3.0*one*t*t*control2.x+t.powi(3)*to.x,
                            y:one.powi(3)*start.y+3.0*one.powi(2)*t*control1.y+3.0*one*t*t*control2.y+t.powi(3)*to.y,
                        };
                        path.push(point);
                    }
                    current=Some(to);total+=steps;
                },
                PathCommand::Close=>{
                    let first=origin.ok_or(GeometryError::InvalidPath)?;
                    let path=paths.last_mut().ok_or(GeometryError::InvalidPath)?;
                    if path.last().is_some_and(|last|last.distance(first)>f32::EPSILON){path.push(first);total+=1;}
                    current=Some(first);
                },
            }
            if total>MAX_FLATTENED_POINTS{return Err(GeometryError::TooManyPoints);}
        }
        Ok(paths)
    }
    pub fn bounds(&self,tolerance:f32)->Result<Option<Bounds>,GeometryError>{
        let paths=self.flatten(tolerance)?;
        let points=paths.into_iter().flatten().collect::<Vec<_>>();
        Ok(if points.is_empty(){None}else{Some(bounds_of(&points))})
    }
    pub fn transformed(&self,transform:AffineTransform)->Result<Self,GeometryError>{
        transform.validate()?;self.validate()?;
        let mut result=Self::new();
        for command in &self.commands{
            match *command{
                PathCommand::MoveTo(point)=>result.move_to(transform.apply(point))?,
                PathCommand::LineTo(point)=>result.line_to(transform.apply(point))?,
                PathCommand::QuadraticTo{control,to}=>result.quadratic_to(transform.apply(control),transform.apply(to))?,
                PathCommand::CubicTo{control1,control2,to}=>result.cubic_to(transform.apply(control1),transform.apply(control2),transform.apply(to))?,
                PathCommand::Close=>result.close()?,
            }
        }
        Ok(result)
    }
    pub fn contains(&self,point:Point,tolerance:f32)->Result<bool,GeometryError>{
        if !finite(point){return Err(GeometryError::InvalidPath);}
        let paths=self.flatten(tolerance)?;let mut inside=false;
        for path in paths{
            if path.len()<3{continue;}
            for index in 0..path.len()-1{
                let a=path[index];let b=path[index+1];
                let crosses=(a.y>point.y)!=(b.y>point.y);
                if crosses{
                    let intersection=(b.x-a.x)*(point.y-a.y)/(b.y-a.y)+a.x;
                    if point.x<intersection{inside=!inside;}
                }
            }
        }
        Ok(inside)
    }
    pub fn distance_to_stroke(&self,point:Point,tolerance:f32)->Result<f32,GeometryError>{
        let paths=self.flatten(tolerance)?;let mut minimum=f32::INFINITY;
        for path in paths{
            for pair in path.windows(2){minimum=minimum.min(distance_to_segment(point,pair[0],pair[1]));}
        }
        Ok(minimum)
    }
}
fn distance_to_segment(point:Point,start:Point,end:Point)->f32{
    let dx=end.x-start.x;let dy=end.y-start.y;let length=dx*dx+dy*dy;
    if length<=f32::EPSILON{return point.distance(start);}
    let t=(((point.x-start.x)*dx+(point.y-start.y)*dy)/length).clamp(0.0,1.0);
    point.distance(Point{x:start.x+t*dx,y:start.y+t*dy})
}
#[derive(Debug,Clone,Copy,PartialEq)]
pub enum ShapeKind{Rectangle,RoundedRectangle{radius:f32},Ellipse,Triangle,Diamond,Pentagon,Hexagon,Star{points:u8,inner_ratio:f32},Arrow}
pub fn build_shape(kind:ShapeKind,bounds:Bounds)->Result<VectorPath,GeometryError>{
    bounds.validate()?;
    if bounds.width<=0.0||bounds.height<=0.0{return Err(GeometryError::InvalidShape);}
    let left=bounds.x;let top=bounds.y;let right=bounds.right();let bottom=bounds.bottom();
    let center=bounds.center();let mut path=VectorPath::new();
    match kind{
        ShapeKind::Rectangle=>polygon(&mut path,&[Point{x:left,y:top},Point{x:right,y:top},Point{x:right,y:bottom},Point{x:left,y:bottom}])?,
        ShapeKind::RoundedRectangle{radius}=>{
            if !radius.is_finite()||radius<0.0{return Err(GeometryError::InvalidShape);}
            let radius=radius.min(bounds.width/2.0).min(bounds.height/2.0);
            let k=0.5522848*radius;
            path.move_to(Point{x:left+radius,y:top})?;
            path.line_to(Point{x:right-radius,y:top})?;
            path.cubic_to(Point{x:right-radius+k,y:top},Point{x:right,y:top+radius-k},Point{x:right,y:top+radius})?;
            path.line_to(Point{x:right,y:bottom-radius})?;
            path.cubic_to(Point{x:right,y:bottom-radius+k},Point{x:right-radius+k,y:bottom},Point{x:right-radius,y:bottom})?;
            path.line_to(Point{x:left+radius,y:bottom})?;
            path.cubic_to(Point{x:left+radius-k,y:bottom},Point{x:left,y:bottom-radius+k},Point{x:left,y:bottom-radius})?;
            path.line_to(Point{x:left,y:top+radius})?;
            path.cubic_to(Point{x:left,y:top+radius-k},Point{x:left+radius-k,y:top},Point{x:left+radius,y:top})?;
            path.close()?;
        },
        ShapeKind::Ellipse=>{
            let rx=bounds.width/2.0;let ry=bounds.height/2.0;let k=0.5522848;
            path.move_to(Point{x:center.x,y:top})?;
            path.cubic_to(Point{x:center.x+k*rx,y:top},Point{x:right,y:center.y-k*ry},Point{x:right,y:center.y})?;
            path.cubic_to(Point{x:right,y:center.y+k*ry},Point{x:center.x+k*rx,y:bottom},Point{x:center.x,y:bottom})?;
            path.cubic_to(Point{x:center.x-k*rx,y:bottom},Point{x:left,y:center.y+k*ry},Point{x:left,y:center.y})?;
            path.cubic_to(Point{x:left,y:center.y-k*ry},Point{x:center.x-k*rx,y:top},Point{x:center.x,y:top})?;
            path.close()?;
        },
        ShapeKind::Triangle=>polygon(&mut path,&[Point{x:center.x,y:top},Point{x:right,y:bottom},Point{x:left,y:bottom}])?,
        ShapeKind::Diamond=>polygon(&mut path,&[Point{x:center.x,y:top},Point{x:right,y:center.y},Point{x:center.x,y:bottom},Point{x:left,y:center.y}])?,
        ShapeKind::Pentagon=>regular_polygon(&mut path,center,bounds.width.min(bounds.height)/2.0,5,-std::f32::consts::FRAC_PI_2)?,
        ShapeKind::Hexagon=>regular_polygon(&mut path,center,bounds.width.min(bounds.height)/2.0,6,0.0)?,
        ShapeKind::Star{points,inner_ratio}=>{
            if !(3..=64).contains(&points)||!inner_ratio.is_finite()||!(0.1..0.9).contains(&inner_ratio){return Err(GeometryError::InvalidShape);}
            let radius=bounds.width.min(bounds.height)/2.0;let mut vertices=Vec::with_capacity(points as usize*2);
            for index in 0..points as usize*2{
                let angle=-std::f32::consts::FRAC_PI_2+index as f32*std::f32::consts::PI/points as f32;
                let r=if index%2==0{radius}else{radius*inner_ratio};
                vertices.push(Point{x:center.x+angle.cos()*r,y:center.y+angle.sin()*r});
            }
            polygon(&mut path,&vertices)?;
        },
        ShapeKind::Arrow=>{
            let middle=top+bounds.height*0.5;
            polygon(&mut path,&[
                Point{x:left,y:top+bounds.height*0.25},
                Point{x:left+bounds.width*0.58,y:top+bounds.height*0.25},
                Point{x:left+bounds.width*0.58,y:top},
                Point{x:right,y:middle},
                Point{x:left+bounds.width*0.58,y:bottom},
                Point{x:left+bounds.width*0.58,y:top+bounds.height*0.75},
                Point{x:left,y:top+bounds.height*0.75},
            ])?;
        },
    }
    Ok(path)
}
fn polygon(path:&mut VectorPath,points:&[Point])->Result<(),GeometryError>{
    if points.len()<2||points.len()>MAX_POLYGON_POINTS{return Err(GeometryError::InvalidShape);}
    path.move_to(points[0])?;
    for point in &points[1..]{path.line_to(*point)?;}
    path.close()
}
fn regular_polygon(path:&mut VectorPath,center:Point,radius:f32,points:u8,rotation:f32)->Result<(),GeometryError>{
    if !(3..=MAX_POLYGON_POINTS as u8).contains(&points)||!radius.is_finite()||radius<=0.0{return Err(GeometryError::InvalidShape);}
    let vertices=(0..points).map(|index|{
        let angle=rotation+index as f32*std::f32::consts::TAU/points as f32;
        Point{x:center.x+angle.cos()*radius,y:center.y+angle.sin()*radius}
    }).collect::<Vec<_>>();
    polygon(path,&vertices)
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum GuideAxis{Vertical,Horizontal}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct SmartGuide{pub axis:GuideAxis,pub position:f32,pub offset:f32,pub source_id:u64}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct GuideObject{pub id:u64,pub bounds:Bounds}
pub fn find_smart_guides(moving:Bounds,objects:&[GuideObject],tolerance:f32)->Result<Vec<SmartGuide>,GeometryError>{
    moving.validate()?;
    if !tolerance.is_finite()||!(0.0..=128.0).contains(&tolerance){return Err(GeometryError::InvalidTolerance);}
    let moving_x=[moving.x,moving.center().x,moving.right()];
    let moving_y=[moving.y,moving.center().y,moving.bottom()];
    let mut best_vertical:Option<SmartGuide>=None;
    let mut best_horizontal:Option<SmartGuide>=None;
    for object in objects{
        object.bounds.validate()?;
        let target_x=[object.bounds.x,object.bounds.center().x,object.bounds.right()];
        let target_y=[object.bounds.y,object.bounds.center().y,object.bounds.bottom()];
        for source in 0..3{
            for target in 0..3{
                let dx=target_x[target]-moving_x[source];
                if dx.abs()<=tolerance&&best_vertical.is_none_or(|best|dx.abs()<best.offset.abs()){
                    best_vertical=Some(SmartGuide{axis:GuideAxis::Vertical,position:target_x[target],offset:dx,source_id:object.id});
                }
                let dy=target_y[target]-moving_y[source];
                if dy.abs()<=tolerance&&best_horizontal.is_none_or(|best|dy.abs()<best.offset.abs()){
                    best_horizontal=Some(SmartGuide{axis:GuideAxis::Horizontal,position:target_y[target],offset:dy,source_id:object.id});
                }
            }
        }
    }
    Ok(best_vertical.into_iter().chain(best_horizontal).collect())
}
pub fn apply_smart_guides(mut bounds:Bounds,guides:&[SmartGuide])->Bounds{
    for guide in guides{
        match guide.axis{
            GuideAxis::Vertical=>bounds.x+=guide.offset,
            GuideAxis::Horizontal=>bounds.y+=guide.offset,
        }
    }
    bounds
}
pub fn snap_bounds_to_grid(mut bounds:Bounds,spacing:f32)->Result<Bounds,GeometryError>{
    if !spacing.is_finite()||!(1.0..=512.0).contains(&spacing){return Err(GeometryError::InvalidShape);}
    bounds.x=(bounds.x/spacing).round()*spacing;
    bounds.y=(bounds.y/spacing).round()*spacing;
    Ok(bounds)
}
pub fn align_bounds(items:&mut [Bounds],horizontal:bool,mode:AlignmentMode)->Result<(),GeometryError>{
    if items.len()<2{return Ok(());}
    if items.len()>10_000{return Err(GeometryError::TooManyPoints);}
    for item in items.iter(){item.validate()?;}
    let reference=match mode{
        AlignmentMode::Start=>if horizontal{items.iter().map(|item|item.x).fold(f32::INFINITY,f32::min)}else{items.iter().map(|item|item.y).fold(f32::INFINITY,f32::min)},
        AlignmentMode::Center=>if horizontal{items[0].center().x}else{items[0].center().y},
        AlignmentMode::End=>if horizontal{items.iter().map(|item|item.right()).fold(f32::NEG_INFINITY,f32::max)}else{items.iter().map(|item|item.bottom()).fold(f32::NEG_INFINITY,f32::max)},
    };
    for item in items{
        match mode{
            AlignmentMode::Start=>if horizontal{item.x=reference}else{item.y=reference},
            AlignmentMode::Center=>if horizontal{item.x=reference-item.width/2.0}else{item.y=reference-item.height/2.0},
            AlignmentMode::End=>if horizontal{item.x=reference-item.width}else{item.y=reference-item.height},
        }
    }
    Ok(())
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum AlignmentMode{Start,Center,End}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn affine_transform_round_trips_points(){
        let transform=AffineTransform::translation(10.0,20.0).multiply(AffineTransform::scale(2.0,3.0));
        let point=Point{x:4.0,y:5.0};let restored=transform.inverse().unwrap().apply(transform.apply(point));
        assert!((restored.x-point.x).abs()<1e-5);assert!((restored.y-point.y).abs()<1e-5);
    }
    #[test]fn affine_rotation_uses_radians(){
        let transform=AffineTransform::rotation(std::f32::consts::FRAC_PI_2).unwrap();
        let point=transform.apply(Point{x:1.0,y:0.0});assert!(point.x.abs()<1e-5);assert!((point.y-1.0).abs()<1e-5);
    }
    #[test]fn rejects_singular_and_non_finite_transforms(){
        assert_eq!(AffineTransform::scale(0.0,1.0).inverse(),Err(GeometryError::SingularTransform));
        assert_eq!(AffineTransform::translation(f32::NAN,0.0).validate(),Err(GeometryError::InvalidTransform));
    }
    #[test]fn transforms_bounds_using_all_four_corners(){
        let bounds=Bounds{x:0.0,y:0.0,width:10.0,height:20.0};
        let rotated=AffineTransform::rotation(std::f32::consts::FRAC_PI_2).unwrap().apply_bounds(bounds);
        assert!((rotated.width-20.0).abs()<1e-5);assert!((rotated.height-10.0).abs()<1e-5);
    }
    #[test]fn flattens_cubic_curves_with_bounded_points(){
        let mut path=VectorPath::new();path.move_to(Point{x:0.0,y:0.0}).unwrap();
        path.cubic_to(Point{x:0.0,y:100.0},Point{x:100.0,y:100.0},Point{x:100.0,y:0.0}).unwrap();
        let flattened=path.flatten(2.0).unwrap();assert!(flattened[0].len()>3);assert!(flattened[0].len()<=130);
    }
    #[test]fn path_contains_points_inside_closed_polygons(){
        let path=build_shape(ShapeKind::Rectangle,Bounds{x:0.0,y:0.0,width:100.0,height:80.0}).unwrap();
        assert!(path.contains(Point{x:50.0,y:40.0},1.0).unwrap());
        assert!(!path.contains(Point{x:150.0,y:40.0},1.0).unwrap());
    }
    #[test]fn stroke_distance_finds_nearest_segment(){
        let mut path=VectorPath::new();path.move_to(Point{x:0.0,y:0.0}).unwrap();path.line_to(Point{x:100.0,y:0.0}).unwrap();
        assert_eq!(path.distance_to_stroke(Point{x:50.0,y:5.0},1.0).unwrap(),5.0);
    }
    #[test]fn builds_supported_vector_shapes(){
        for shape in [ShapeKind::Rectangle,ShapeKind::RoundedRectangle{radius:12.0},ShapeKind::Ellipse,ShapeKind::Triangle,ShapeKind::Diamond,ShapeKind::Pentagon,ShapeKind::Hexagon,ShapeKind::Star{points:5,inner_ratio:0.5},ShapeKind::Arrow]{
            let path=build_shape(shape,Bounds{x:0.0,y:0.0,width:100.0,height:80.0}).unwrap();assert!(path.bounds(1.0).unwrap().is_some());
        }
    }
    #[test]fn rejects_invalid_star_parameters(){
        assert_eq!(build_shape(ShapeKind::Star{points:2,inner_ratio:0.5},Bounds{x:0.0,y:0.0,width:100.0,height:100.0}),Err(GeometryError::InvalidShape));
    }
    #[test]fn smart_guides_detect_nearest_edge_and_center_alignments(){
        let moving=Bounds{x:10.0,y:10.0,width:40.0,height:40.0};
        let objects=[GuideObject{id:1,bounds:Bounds{x:55.0,y:10.0,width:40.0,height:40.0}}];
        let guides=find_smart_guides(moving,&objects,6.0).unwrap();
        assert!(guides.iter().any(|guide|guide.axis==GuideAxis::Vertical&&guide.offset==5.0));
    }
    #[test]fn smart_guides_snap_bounds_to_target_positions(){
        let bounds=Bounds{x:10.0,y:10.0,width:40.0,height:40.0};
        let guides=[SmartGuide{axis:GuideAxis::Vertical,position:20.0,offset:5.0,source_id:1}];
        assert_eq!(apply_smart_guides(bounds,&guides).x,15.0);
    }
    #[test]fn grid_snap_is_idempotent(){
        let bounds=Bounds{x:13.0,y:29.0,width:40.0,height:40.0};
        let snapped=snap_bounds_to_grid(bounds,8.0).unwrap();assert_eq!(snapped.x,16.0);assert_eq!(snapped.y,32.0);
        assert_eq!(snap_bounds_to_grid(snapped,8.0).unwrap(),snapped);
    }
    #[test]fn alignment_modes_handle_start_center_and_end(){
        let mut items=[Bounds{x:10.0,y:10.0,width:20.0,height:20.0},Bounds{x:80.0,y:40.0,width:40.0,height:40.0}];
        align_bounds(&mut items,true,AlignmentMode::Center).unwrap();assert_eq!(items[0].center().x,items[1].center().x);
        align_bounds(&mut items,false,AlignmentMode::Start).unwrap();assert_eq!(items[0].y,items[1].y);
    }
}