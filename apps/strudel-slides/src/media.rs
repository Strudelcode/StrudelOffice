//! Local image asset inspection and memory-aware media catalog.
use std::path::{Path,PathBuf};
pub const MAX_MEDIA_ASSETS:usize=1_000;
pub const MAX_IMAGE_BYTES:u64=32*1024*1024;
pub const MAX_TOTAL_MEDIA_BYTES:u64=512*1024*1024;
pub const MAX_IMAGE_DIMENSION:u32=32_768;
pub const MAX_IMAGE_PIXELS:u64=200_000_000;
pub const MAX_HEADER_SCAN_BYTES:usize=1024*1024;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum ImageFormat{Png,Jpeg,WebP}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct ImageDimensions{pub width:u32,pub height:u32}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct MediaAsset{
    pub id:u64,
    pub path:PathBuf,
    pub file_name:String,
    pub format:ImageFormat,
    pub bytes:u64,
    pub dimensions:ImageDimensions,
    pub alt_text:String,
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum MediaError{NotFound,UnsupportedFormat,TooLarge,InvalidImage,InvalidDimensions,TooManyAssets,DuplicatePath,AltTextTooLong,Io(String)}
impl std::fmt::Display for MediaError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::NotFound=>"media file does not exist",Self::UnsupportedFormat=>"only PNG, JPEG and WebP images are supported",Self::TooLarge=>"image exceeds the configured file-size limit",Self::InvalidImage=>"image header is invalid or truncated",Self::InvalidDimensions=>"image dimensions exceed supported limits",Self::TooManyAssets=>"media catalog is full",Self::DuplicatePath=>"image is already present in the catalog",Self::AltTextTooLong=>"alternative text exceeds the supported length",Self::Io(message)=>message})}}
impl std::error::Error for MediaError{}
fn dimensions_valid(dimensions:ImageDimensions)->bool{
    dimensions.width>0&&dimensions.height>0
        &&dimensions.width<=MAX_IMAGE_DIMENSION&&dimensions.height<=MAX_IMAGE_DIMENSION
        &&(dimensions.width as u64)*(dimensions.height as u64)<=MAX_IMAGE_PIXELS
}
fn read_u24_le(bytes:&[u8])->u32{bytes[0] as u32|((bytes[1] as u32)<<8)|((bytes[2] as u32)<<16)}
fn inspect_png(bytes:&[u8])->Result<ImageDimensions,MediaError>{
    if bytes.len()<24||&bytes[..8]!=b"\x89PNG\r\n\x1a\n"||&bytes[12..16]!=b"IHDR"{return Err(MediaError::InvalidImage);}
    Ok(ImageDimensions{width:u32::from_be_bytes(bytes[16..20].try_into().unwrap()),height:u32::from_be_bytes(bytes[20..24].try_into().unwrap())})
}
fn inspect_webp(bytes:&[u8])->Result<ImageDimensions,MediaError>{
    if bytes.len()<30||&bytes[..4]!=b"RIFF"||&bytes[8..12]!=b"WEBP"{return Err(MediaError::InvalidImage);}
    match &bytes[12..16]{
        b"VP8X"=>Ok(ImageDimensions{width:read_u24_le(&bytes[24..27])+1,height:read_u24_le(&bytes[27..30])+1}),
        b"VP8 "=>{
            if bytes.len()<30||bytes[23..26]!=[0x9d,0x01,0x2a]{return Err(MediaError::InvalidImage);}
            let width=u16::from_le_bytes([bytes[26],bytes[27]])&0x3fff;
            let height=u16::from_le_bytes([bytes[28],bytes[29]])&0x3fff;
            Ok(ImageDimensions{width:width as u32,height:height as u32})
        },
        b"VP8L"=>{
            if bytes.len()<25||bytes[20]!=0x2f{return Err(MediaError::InvalidImage);}
            let bits=u32::from_le_bytes([bytes[21],bytes[22],bytes[23],bytes[24]]);
            Ok(ImageDimensions{width:(bits&0x3fff)+1,height:((bits>>14)&0x3fff)+1})
        },
        _=>Err(MediaError::InvalidImage),
    }
}
fn inspect_jpeg(bytes:&[u8])->Result<ImageDimensions,MediaError>{
    if bytes.len()<4||bytes[..2]!=[0xff,0xd8]{return Err(MediaError::InvalidImage);}
    let mut index=2usize;
    while index+4<=bytes.len(){
        if bytes[index]!=0xff{index+=1;continue;}
        while index<bytes.len()&&bytes[index]==0xff{index+=1;}
        if index>=bytes.len(){break;}
        let marker=bytes[index];index+=1;
        if marker==0xd9||marker==0xda{break;}
        if matches!(marker,0xd8|0x01)||((0xd0..=0xd7).contains(&marker)){continue;}
        if index+2>bytes.len(){break;}
        let length=u16::from_be_bytes([bytes[index],bytes[index+1]]) as usize;
        if length<2||index+length>bytes.len(){return Err(MediaError::InvalidImage);}
        if matches!(marker,0xc0..=0xc3|0xc5..=0xc7|0xc9..=0xcb|0xcd..=0xcf){
            if length<7{return Err(MediaError::InvalidImage);}
            let height=u16::from_be_bytes([bytes[index+3],bytes[index+4]]) as u32;
            let width=u16::from_be_bytes([bytes[index+5],bytes[index+6]]) as u32;
            return Ok(ImageDimensions{width,height});
        }
        index+=length;
    }
    Err(MediaError::InvalidImage)
}
pub fn inspect_image(path:&Path)->Result<(ImageFormat,u64,ImageDimensions),MediaError>{
    let metadata=std::fs::metadata(path).map_err(|error|MediaError::Io(error.to_string()))?;
    if !metadata.is_file(){return Err(MediaError::NotFound);}
    if metadata.len()==0||metadata.len()>MAX_IMAGE_BYTES{return Err(MediaError::TooLarge);}
    let mut file=std::fs::File::open(path).map_err(|error|MediaError::Io(error.to_string()))?;
    use std::io::Read;
    let mut header=vec![0u8;metadata.len().min(MAX_HEADER_SCAN_BYTES as u64) as usize];
    let read=file.read(&mut header).map_err(|error|MediaError::Io(error.to_string()))?;
    header.truncate(read);
    let (format,dimensions)=if header.starts_with(b"\x89PNG\r\n\x1a\n"){(ImageFormat::Png,inspect_png(&header)?)}else if header.starts_with(b"RIFF"){(ImageFormat::WebP,inspect_webp(&header)?)}else if header.starts_with(&[0xff,0xd8]){(ImageFormat::Jpeg,inspect_jpeg(&header)?)}else{return Err(MediaError::UnsupportedFormat);};
    if !dimensions_valid(dimensions){return Err(MediaError::InvalidDimensions);}
    Ok((format,metadata.len(),dimensions))
}
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct MediaCatalog{pub assets:Vec<MediaAsset>,next_id:u64,total_bytes:u64}
impl MediaCatalog{
    pub fn total_bytes(&self)->u64{self.total_bytes}
    pub fn add_file(&mut self,path:&Path,alt_text:impl Into<String>)->Result<u64,MediaError>{
        let alt_text=alt_text.into();
        if alt_text.len()>4096{return Err(MediaError::AltTextTooLong);}
        let canonical=std::fs::canonicalize(path).map_err(|error|MediaError::Io(error.to_string()))?;
        if self.assets.iter().any(|asset|asset.path==canonical){return Err(MediaError::DuplicatePath);}
        if self.assets.len()>=MAX_MEDIA_ASSETS{return Err(MediaError::TooManyAssets);}
        let(format,bytes,dimensions)=inspect_image(&canonical)?;
        if self.total_bytes.saturating_add(bytes)>MAX_TOTAL_MEDIA_BYTES{return Err(MediaError::TooLarge);}
        self.next_id=self.next_id.checked_add(1).ok_or(MediaError::TooManyAssets)?;
        let id=self.next_id;
        let file_name=canonical.file_name().and_then(|name|name.to_str()).unwrap_or("image").to_owned();
        self.assets.push(MediaAsset{id,path:canonical,file_name,format,bytes,dimensions,alt_text});
        self.total_bytes+=bytes;
        Ok(id)
    }
    pub fn get(&self,id:u64)->Option<&MediaAsset>{self.assets.iter().find(|asset|asset.id==id)}
    pub fn remove(&mut self,id:u64)->bool{
        let Some(index)=self.assets.iter().position(|asset|asset.id==id)else{return false;};
        let asset=self.assets.remove(index);self.total_bytes=self.total_bytes.saturating_sub(asset.bytes);true
    }
    pub fn update_alt_text(&mut self,id:u64,text:impl Into<String>)->Result<(),MediaError>{
        let text=text.into();if text.len()>4096{return Err(MediaError::AltTextTooLong);}
        let asset=self.assets.iter_mut().find(|asset|asset.id==id).ok_or(MediaError::NotFound)?;
        asset.alt_text=text;Ok(())
    }
    pub fn validate(&self)->Result<(),MediaError>{
        if self.assets.len()>MAX_MEDIA_ASSETS||self.total_bytes>MAX_TOTAL_MEDIA_BYTES{return Err(MediaError::TooLarge);}
        let mut total=0u64;
        for asset in &self.assets{
            if asset.bytes==0||asset.bytes>MAX_IMAGE_BYTES||!dimensions_valid(asset.dimensions)||asset.alt_text.len()>4096{return Err(MediaError::InvalidImage);}
            total=total.saturating_add(asset.bytes);
        }
        if total!=self.total_bytes{return Err(MediaError::InvalidImage);}Ok(())
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn png(path:&Path,width:u32,height:u32){
        let mut bytes=vec![0u8;24];bytes[..8].copy_from_slice(b"\x89PNG\r\n\x1a\n");bytes[12..16].copy_from_slice(b"IHDR");
        bytes[16..20].copy_from_slice(&width.to_be_bytes());bytes[20..24].copy_from_slice(&height.to_be_bytes());
        std::fs::write(path,bytes).unwrap();
    }
    #[test]fn reads_png_dimensions_without_decoding_pixels(){
        let directory=tempfile::tempdir().unwrap();let path=directory.path().join("test.png");png(&path,640,480);
        let(format,bytes,dimensions)=inspect_image(&path).unwrap();assert_eq!(format,ImageFormat::Png);assert_eq!(dimensions,ImageDimensions{width:640,height:480});assert_eq!(bytes,24);
    }
    #[test]fn rejects_invalid_png_dimensions(){
        let directory=tempfile::tempdir().unwrap();let path=directory.path().join("invalid.png");png(&path,0,100);
        assert_eq!(inspect_image(&path),Err(MediaError::InvalidDimensions));
    }
    #[test]fn rejects_unsupported_formats(){
        let directory=tempfile::tempdir().unwrap();let path=directory.path().join("file.gif");std::fs::write(&path,b"GIF89a").unwrap();
        assert_eq!(inspect_image(&path),Err(MediaError::UnsupportedFormat));
    }
    #[test]fn catalog_tracks_memory_and_prevents_duplicate_assets(){
        let directory=tempfile::tempdir().unwrap();let path=directory.path().join("photo.png");png(&path,10,10);
        let mut catalog=MediaCatalog::default();let id=catalog.add_file(&path,"A photo").unwrap();
        assert_eq!(catalog.total_bytes(),24);assert_eq!(catalog.get(id).unwrap().alt_text,"A photo");
        assert_eq!(catalog.add_file(&path,"Again"),Err(MediaError::DuplicatePath));
        assert!(catalog.remove(id));assert_eq!(catalog.total_bytes(),0);
    }
    #[test]fn updates_alt_text_and_validates_catalog_accounting(){
        let directory=tempfile::tempdir().unwrap();let path=directory.path().join("photo.png");png(&path,20,20);
        let mut catalog=MediaCatalog::default();let id=catalog.add_file(&path,"").unwrap();catalog.update_alt_text(id,"Product photo").unwrap();
        assert_eq!(catalog.assets[0].alt_text,"Product photo");assert!(catalog.validate().is_ok());
    }
    #[test]fn rejects_alt_text_over_limit(){
        let directory=tempfile::tempdir().unwrap();let path=directory.path().join("photo.png");png(&path,20,20);
        let mut catalog=MediaCatalog::default();assert_eq!(catalog.add_file(&path,"x".repeat(4097)),Err(MediaError::AltTextTooLong));
    }
}
