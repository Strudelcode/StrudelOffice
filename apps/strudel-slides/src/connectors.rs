//! Connector geometry and bounded orthogonal routing around slide objects.
use crate::presentation::{Rect,Slide};
use std::collections::{BinaryHeap,HashMap,HashSet};
use std::cmp::Reverse;
pub const ROUTE_GRID:f32=16.0;
pub const MAX_ROUTE_NODES:usize=50_000;
pub const MAX_ROUTE_POINTS:usize=512;
#[derive(Debug,Clone,Copy,PartialEq,Eq,Hash)]pub enum Anchor{Center,Top,Right,Bottom,Left}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum ConnectorKind{Straight,Orthogonal,Curved}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum ArrowHead{None,Triangle,Open,Diamond,Circle}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum LineDash{Solid,Dashed,Dotted}
#[derive(Debug,Clone,Copy,PartialEq)]pub struct ConnectorEndpoint{pub object_id:u64,pub anchor:Anchor}
#[derive(Debug,Clone,PartialEq)]pub struct ConnectorStyle{pub color:String,pub width:f32,pub dash:LineDash,pub start_arrow:ArrowHead,pub end_arrow:ArrowHead}
impl Default for ConnectorStyle{fn default()->Self{Self{color:"#4B5563".into(),width:2.0,dash:LineDash::Solid,start_arrow:ArrowHead::None,end_arrow:ArrowHead::Triangle}}}
#[derive(Debug,Clone,PartialEq)]pub struct Connector{pub id:u64,pub start:ConnectorEndpoint,pub end:ConnectorEndpoint,pub kind:ConnectorKind,pub style:ConnectorStyle,pub label:String,pub routing_padding:f32}
#[derive(Debug,Clone,Copy,PartialEq)]pub struct Point{pub x:f32,pub y:f32}
#[derive(Debug,Clone,Copy,PartialEq)]pub enum PathSegment{Line{from:Point,to:Point},Cubic{start:Point,control1:Point,control2:Point,end:Point}}
#[derive(Debug,Clone,PartialEq)]pub struct ConnectorRoute{pub segments:Vec<PathSegment>,pub start:Point,pub end:Point,pub used_fallback:bool}
#[derive(Debug,Clone,PartialEq,Eq)]pub enum ConnectorError{MissingObject,InvalidStyle,InvalidGeometry,RouteLimit,InvalidColor}
impl std::fmt::Display for ConnectorError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::MissingObject=>"connector endpoint object does not exist",Self::InvalidStyle=>"connector style is invalid",Self::InvalidGeometry=>"connector geometry is invalid",Self::RouteLimit=>"connector route exceeded the bounded search limit",Self::InvalidColor=>"connector color must use #RRGGBB"})}}
impl std::error::Error for ConnectorError{}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Hash,PartialOrd,Ord)]struct GridPoint{x:i32,y:i32}
fn valid_color(value:&str)->bool{value.len()==7&&value.starts_with('#')&&value[1..].bytes().all(|byte|byte.is_ascii_hexdigit())}
fn anchor_point(bounds:Rect,anchor:Anchor)->Point{match anchor{Anchor::Center=>Point{x:bounds.x+bounds.width/2.0,y:bounds.y+bounds.height/2.0},Anchor::Top=>Point{x:bounds.x+bounds.width/2.0,y:bounds.y},Anchor::Right=>Point{x:bounds.x+bounds.width,y:bounds.y+bounds.height/2.0},Anchor::Bottom=>Point{x:bounds.x+bounds.width/2.0,y:bounds.y+bounds.height},Anchor::Left=>Point{x:bounds.x,y:bounds.y+bounds.height/2.0}}}
fn inside(point:Point,rect:Rect,padding:f32)->bool{point.x>=rect.x-padding&&point.x<=rect.x+rect.width+padding&&point.y>=rect.y-padding&&point.y<=rect.y+rect.height+padding}
fn intersects(a:Point,b:Point,rect:Rect,padding:f32)->bool{
 let expanded=Rect{x:rect.x-padding,y:rect.y-padding,width:rect.width+padding*2.0,height:rect.height+padding*2.0};
 if (a.x-b.x).abs()<0.001{let x=a.x;if x<=expanded.x||x>=expanded.x+expanded.width{return false;}let low=a.y.min(b.y);let high=a.y.max(b.y);low<expanded.y+expanded.height&&high>expanded.y}
 else if (a.y-b.y).abs()<0.001{let y=a.y;if y<=expanded.y||y>=expanded.y+expanded.height{return false;}let low=a.x.min(b.x);let high=a.x.max(b.x);low<expanded.x+expanded.width&&high>expanded.x}
 else{false}
}
fn simplify(points:&mut Vec<Point>){let mut index=1;while index+1<points.len(){let a=points[index-1];let b=points[index];let c=points[index+1];let collinear=((a.x-b.x).abs()<0.001&&(b.x-c.x).abs()<0.001)||((a.y-b.y).abs()<0.001&&(b.y-c.y).abs()<0.001);if collinear{points.remove(index);}else{index+=1;}}}
fn route_clear(points:&[Point],obstacles:&[Rect],padding:f32)->bool{points.windows(2).all(|pair|obstacles.iter().all(|obstacle|!intersects(pair[0],pair[1],*obstacle,padding)))}
fn dogleg(start:Point,end:Point,horizontal_first:bool)->Vec<Point>{if horizontal_first{vec![start,Point{x:end.x,y:start.y},end]}else{vec![start,Point{x:start.x,y:end.y},end]}}
fn to_grid(point:Point)->GridPoint{GridPoint{x:(point.x/ROUTE_GRID).round() as i32,y:(point.y/ROUTE_GRID).round() as i32}}
fn from_grid(point:GridPoint)->Point{Point{x:point.x as f32*ROUTE_GRID,y:point.y as f32*ROUTE_GRID}}
fn blocked(point:GridPoint,obstacles:&[Rect],padding:f32)->bool{let position=from_grid(point);obstacles.iter().any(|rect|inside(position,*rect,padding))}
fn heuristic(a:GridPoint,b:GridPoint)->i32{(a.x-b.x).abs()+(a.y-b.y).abs()}
fn astar(start:Point,end:Point,obstacles:&[Rect],padding:f32,canvas:Rect)->Result<Option<Vec<Point>>,ConnectorError>{
 let source=to_grid(start);let target=to_grid(end);let min_x=(canvas.x/ROUTE_GRID).floor() as i32;let min_y=(canvas.y/ROUTE_GRID).floor() as i32;
 let max_x=((canvas.x+canvas.width)/ROUTE_GRID).ceil() as i32;let max_y=((canvas.y+canvas.height)/ROUTE_GRID).ceil() as i32;
 let mut frontier=BinaryHeap::new();frontier.push(Reverse((heuristic(source,target),0i32,source)));
 let mut cost=HashMap::new();cost.insert(source,0i32);let mut came_from=HashMap::new();let directions=[GridPoint{x:1,y:0},GridPoint{x:-1,y:0},GridPoint{x:0,y:1},GridPoint{x:0,y:-1}];let mut visited=0usize;
 while let Some(Reverse((_priority,current_cost,current)))=frontier.pop(){
  if current==target{let mut path=vec![target];let mut cursor=target;while cursor!=source{cursor=*came_from.get(&cursor).ok_or(ConnectorError::InvalidGeometry)?;path.push(cursor);}path.reverse();let mut points=path.into_iter().map(from_grid).collect::<Vec<_>>();if let Some(first)=points.first_mut(){*first=start;}if let Some(last)=points.last_mut(){*last=end;}simplify(&mut points);if points.len()>MAX_ROUTE_POINTS{return Err(ConnectorError::RouteLimit);}return Ok(Some(points));}
  visited+=1;if visited>MAX_ROUTE_NODES{return Err(ConnectorError::RouteLimit);}
  if cost.get(&current).is_some_and(|known|current_cost>*known){continue;}
  for direction in directions{
   let next=GridPoint{x:current.x+direction.x,y:current.y+direction.y};
   if next.x<min_x||next.x>max_x||next.y<min_y||next.y>max_y||blocked(next,obstacles,padding)&&next!=target{continue;}
   let next_cost=current_cost+1;if cost.get(&next).is_some_and(|known|*known<=next_cost){continue;}
   cost.insert(next,next_cost);came_from.insert(next,current);frontier.push(Reverse((next_cost+heuristic(next,target),next_cost,next)));
  }
 }
 Ok(None)
}
impl Connector{
 pub fn validate(&self)->Result<(),ConnectorError>{if self.id==0||self.start.object_id==self.end.object_id||!self.routing_padding.is_finite()||!(0.0..=256.0).contains(&self.routing_padding)||!self.style.width.is_finite()||!(0.25..=32.0).contains(&self.style.width){return Err(ConnectorError::InvalidStyle);}if !valid_color(&self.style.color){return Err(ConnectorError::InvalidColor);}if self.label.len()>4096{return Err(ConnectorError::InvalidStyle);}Ok(())}
 pub fn route(&self,slide:&Slide,canvas:Rect)->Result<ConnectorRoute,ConnectorError>{
  self.validate()?;canvas.validate().map_err(|_|ConnectorError::InvalidGeometry)?;
  let start_object=slide.objects.iter().find(|object|object.id==self.start.object_id).ok_or(ConnectorError::MissingObject)?;
  let end_object=slide.objects.iter().find(|object|object.id==self.end.object_id).ok_or(ConnectorError::MissingObject)?;
  let start=anchor_point(start_object.bounds,self.start.anchor);let end=anchor_point(end_object.bounds,self.end.anchor);
  let obstacles=slide.objects.iter().filter(|object|object.id!=self.start.object_id&&object.id!=self.end.object_id).map(|object|object.bounds).collect::<Vec<_>>();
  let mut points=match self.kind{
   ConnectorKind::Straight=>vec![start,end],
   ConnectorKind::Curved=>vec![start,end],
   ConnectorKind::Orthogonal=>{
    let horizontal=dogleg(start,end,true);let vertical=dogleg(start,end,false);
    if route_clear(&horizontal,&obstacles,self.routing_padding){horizontal}
    else if route_clear(&vertical,&obstacles,self.routing_padding){vertical}
    else if let Some(route)=astar(start,end,&obstacles,self.routing_padding,canvas)?{route}
    else{return Ok(ConnectorRoute{segments:vec![PathSegment::Line{from:start,to:Point{x:end.x,y:start.y}},PathSegment::Line{from:Point{x:end.x,y:start.y},to:end}],start,end,used_fallback:true});}
   }
  };
  if points.len()>MAX_ROUTE_POINTS{return Err(ConnectorError::RouteLimit);}
  let segments=if self.kind==ConnectorKind::Curved{
   let distance=(end.x-start.x).abs().max((end.y-start.y).abs())*0.4;
   vec![PathSegment::Cubic{start,control1:Point{x:start.x+distance,y:start.y},control2:Point{x:end.x-distance,y:end.y},end}]
  }else{points.drain(..).collect::<Vec<_>>().windows(2).map(|pair|PathSegment::Line{from:pair[0],to:pair[1]}).collect()};
  Ok(ConnectorRoute{segments,start,end,used_fallback:false})
 }
}
#[derive(Debug,Clone,Copy,PartialEq)]pub struct ArrowGeometry{pub tip:Point,pub left:Point,pub right:Point}
pub fn arrow_geometry(tip:Point,previous:Point,size:f32)->Result<ArrowGeometry,ConnectorError>{
 if !size.is_finite()||!(2.0..=128.0).contains(&size){return Err(ConnectorError::InvalidStyle);}
 let dx=tip.x-previous.x;let dy=tip.y-previous.y;let length=(dx*dx+dy*dy).sqrt();if length<=f32::EPSILON{return Err(ConnectorError::InvalidGeometry);}
 let ux=dx/length;let uy=dy/length;let base=Point{x:tip.x-ux*size,y:tip.y-uy*size};let half=size*0.45;
 Ok(ArrowGeometry{tip,left:Point{x:base.x-uy*half,y:base.y+ux*half},right:Point{x:base.x+uy*half,y:base.y-ux*half}})
}
#[cfg(test)]mod tests{
 use super::*;use crate::presentation::{Rect,Slide,SlideObject};
 fn slide()->Slide{let mut s=Slide::blank(1);s.add_object(Rect{x:40.0,y:80.0,width:80.0,height:60.0},SlideObject::Rectangle{fill:"#FFFFFF".into(),outline:"#000000".into(),outline_width:1.0}).unwrap();s.add_object(Rect{x:420.0,y:80.0,width:80.0,height:60.0},SlideObject::Ellipse{fill:"#FFFFFF".into(),outline:"#000000".into(),outline_width:1.0}).unwrap();s}
 fn connector(kind:ConnectorKind)->Connector{Connector{id:1,start:ConnectorEndpoint{object_id:1,anchor:Anchor::Right},end:ConnectorEndpoint{object_id:2,anchor:Anchor::Left},kind,style:ConnectorStyle::default(),label:String::new(),routing_padding:8.0}}
 fn canvas()->Rect{Rect{x:0.0,y:0.0,width:800.0,height:600.0}}
 #[test]fn resolves_object_anchors(){let route=connector(ConnectorKind::Straight).route(&slide(),canvas()).unwrap();assert_eq!(route.start,Point{x:120.0,y:110.0});assert_eq!(route.end,Point{x:420.0,y:110.0});}
 #[test]fn straight_routes_create_one_segment(){assert_eq!(connector(ConnectorKind::Straight).route(&slide(),canvas()).unwrap().segments.len(),1);}
 #[test]fn curved_routes_create_a_cubic_segment(){assert!(matches!(connector(ConnectorKind::Curved).route(&slide(),canvas()).unwrap().segments[0],PathSegment::Cubic{..}));}
 #[test]fn orthogonal_routes_are_axis_aligned(){let route=connector(ConnectorKind::Orthogonal).route(&slide(),canvas()).unwrap();assert!(route.segments.iter().all(|segment|match segment{PathSegment::Line{from,to}=>(from.x-to.x).abs()<0.001||(from.y-to.y).abs()<0.001,_=>false}));}
 #[test]fn orthogonal_routing_avoids_intermediate_objects(){let mut s=slide();s.add_object(Rect{x:240.0,y:60.0,width:60.0,height:100.0},SlideObject::Rectangle{fill:"#eee".into(),outline:"#000".into(),outline_width:1.0}).unwrap();let route=connector(ConnectorKind::Orthogonal).route(&s,canvas()).unwrap();assert!(!route.used_fallback);assert!(route.segments.len()>=2);}
 #[test]fn rejects_missing_endpoint_objects(){let mut c=connector(ConnectorKind::Straight);c.end.object_id=99;assert_eq!(c.route(&slide(),canvas()),Err(ConnectorError::MissingObject));}
 #[test]fn rejects_invalid_color_and_width(){let mut c=connector(ConnectorKind::Straight);c.style.color="red".into();assert_eq!(c.validate(),Err(ConnectorError::InvalidColor));c.style.color="#FFFFFF".into();c.style.width=f32::NAN;assert_eq!(c.validate(),Err(ConnectorError::InvalidStyle));}
 #[test]fn arrow_geometry_is_finite_and_oriented(){let arrow=arrow_geometry(Point{x:10.0,y:0.0},Point{x:0.0,y:0.0},8.0).unwrap();assert_eq!(arrow.tip,Point{x:10.0,y:0.0});assert!(arrow.left.y>0.0&&arrow.right.y<0.0);}
 #[test]fn arrow_geometry_rejects_zero_length_and_invalid_size(){assert_eq!(arrow_geometry(Point{x:0.0,y:0.0},Point{x:0.0,y:0.0},8.0),Err(ConnectorError::InvalidGeometry));assert_eq!(arrow_geometry(Point{x:1.0,y:0.0},Point{x:0.0,y:0.0},1.0),Err(ConnectorError::InvalidStyle));}
}
