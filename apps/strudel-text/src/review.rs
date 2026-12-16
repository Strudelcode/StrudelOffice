//! Comments and tracked-change model for document review workflows.
use crate::rich_text::TextRange;
use crate::text_buffer::{TextBuffer,TextBufferError,TextHistory};
pub const MAX_COMMENT_THREADS:usize=10_000;
pub const MAX_REPLIES_PER_THREAD:usize=100;
pub const MAX_REVIEW_TEXT_BYTES:usize=4_096;
pub const MAX_TRACKED_CHANGES:usize=100_000;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum ChangeState{Pending,Accepted,Rejected}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum ChangeKind{Insert,Delete,Replace}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct CommentReply{
    pub id:u64,
    pub author:String,
    pub body:String,
    pub created_at_unix_ms:u64,
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct CommentThread{
    pub id:u64,
    pub range:TextRange,
    pub author:String,
    pub body:String,
    pub created_at_unix_ms:u64,
    pub resolved:bool,
    pub replies:Vec<CommentReply>,
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct TrackedChange{
    pub id:u64,
    pub range:TextRange,
    pub before:String,
    pub after:String,
    pub author:String,
    pub kind:ChangeKind,
    pub state:ChangeState,
    pub created_at_unix_ms:u64,
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum ReviewError{
    InvalidRange,
    EmptyComment,
    TextTooLong,
    TooManyThreads,
    TooManyReplies,
    TooManyChanges,
    OverlappingChanges,
    MissingThread,
    MissingChange,
    StaleChange,
    Buffer(TextBufferError),
}
impl From<TextBufferError> for ReviewError{
    fn from(error:TextBufferError)->Self{Self::Buffer(error)}
}
impl std::fmt::Display for ReviewError{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        f.write_str(match self{
            Self::InvalidRange=>"review range is invalid",
            Self::EmptyComment=>"comment text cannot be empty",
            Self::TextTooLong=>"review text exceeds the supported length",
            Self::TooManyThreads=>"document has too many comment threads",
            Self::TooManyReplies=>"comment thread has too many replies",
            Self::TooManyChanges=>"document has too many tracked changes",
            Self::OverlappingChanges=>"tracked changes cannot overlap",
            Self::MissingThread=>"comment thread does not exist",
            Self::MissingChange=>"tracked change does not exist",
            Self::StaleChange=>"tracked change no longer matches the document text",
            Self::Buffer(error)=>return write!(f,"{error}"),
        })
    }
}
impl std::error::Error for ReviewError{}
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct ReviewStore{
    pub comments:Vec<CommentThread>,
    pub changes:Vec<TrackedChange>,
    next_comment_id:u64,
    next_reply_id:u64,
    next_change_id:u64,
}
fn validate_text(value:&str)->Result<(),ReviewError>{
    if value.trim().is_empty(){return Err(ReviewError::EmptyComment);}
    if value.len()>MAX_REVIEW_TEXT_BYTES{return Err(ReviewError::TextTooLong);}
    Ok(())
}
fn shift_position(position:usize,range:TextRange,inserted:usize)->usize{
    if position<=range.start{return position;}
    if position>=range.end{
        if inserted>=range.len(){position.saturating_add(inserted-range.len())}
        else{position.saturating_sub(range.len()-inserted)}
    }else{range.start+inserted}
}
fn shift_range(anchor:TextRange,edited:TextRange,inserted:usize)->TextRange{
    let start=shift_position(anchor.start,edited,inserted);
    let end=shift_position(anchor.end,edited,inserted).max(start);
    TextRange{start,end}
}
impl ReviewStore{
    pub fn add_comment(
        &mut self,
        range:TextRange,
        author:impl Into<String>,
        body:impl Into<String>,
        created_at_unix_ms:u64,
        document_len:usize,
    )->Result<u64,ReviewError>{
        if range.start>range.end||range.end>document_len{return Err(ReviewError::InvalidRange);}
        let author=author.into();
        let body=body.into();
        validate_text(&author)?;
        validate_text(&body)?;
        if self.comments.len()>=MAX_COMMENT_THREADS{return Err(ReviewError::TooManyThreads);}
        self.next_comment_id=self.next_comment_id.checked_add(1).ok_or(ReviewError::TooManyThreads)?;
        let id=self.next_comment_id;
        self.comments.push(CommentThread{
            id,range,author,body,created_at_unix_ms,resolved:false,replies:Vec::new(),
        });
        Ok(id)
    }
    pub fn reply(
        &mut self,
        thread_id:u64,
        author:impl Into<String>,
        body:impl Into<String>,
        created_at_unix_ms:u64,
    )->Result<u64,ReviewError>{
        let author=author.into();
        let body=body.into();
        validate_text(&author)?;
        validate_text(&body)?;
        let thread=self.comments.iter_mut().find(|thread|thread.id==thread_id)
            .ok_or(ReviewError::MissingThread)?;
        if thread.replies.len()>=MAX_REPLIES_PER_THREAD{return Err(ReviewError::TooManyReplies);}
        self.next_reply_id=self.next_reply_id.checked_add(1).ok_or(ReviewError::TooManyReplies)?;
        let id=self.next_reply_id;
        thread.replies.push(CommentReply{id,author,body,created_at_unix_ms});
        Ok(id)
    }
    pub fn resolve_comment(&mut self,thread_id:u64,resolved:bool)->Result<(),ReviewError>{
        let thread=self.comments.iter_mut().find(|thread|thread.id==thread_id)
            .ok_or(ReviewError::MissingThread)?;
        thread.resolved=resolved;
        Ok(())
    }
    pub fn remove_comment(&mut self,thread_id:u64)->bool{
        let old=self.comments.len();
        self.comments.retain(|thread|thread.id!=thread_id);
        old!=self.comments.len()
    }
    pub fn add_change(
        &mut self,
        range:TextRange,
        before:impl Into<String>,
        after:impl Into<String>,
        author:impl Into<String>,
        created_at_unix_ms:u64,
    )->Result<u64,ReviewError>{
        let before=before.into();
        let after=after.into();
        let author=author.into();
        if before.len()>MAX_REVIEW_TEXT_BYTES||after.len()>MAX_REVIEW_TEXT_BYTES{
            return Err(ReviewError::TextTooLong);
        }
        validate_text(&author)?;
        if range.start>range.end{return Err(ReviewError::InvalidRange);}
        if self.changes.len()>=MAX_TRACKED_CHANGES{return Err(ReviewError::TooManyChanges);}
        if self.changes.iter().any(|change|change.state==ChangeState::Pending&&change.range.overlaps(range)){
            return Err(ReviewError::OverlappingChanges);
        }
        self.next_change_id=self.next_change_id.checked_add(1).ok_or(ReviewError::TooManyChanges)?;
        let kind=match(before.is_empty(),after.is_empty()){
            (true,false)=>ChangeKind::Insert,(false,true)=>ChangeKind::Delete,_=>ChangeKind::Replace,
        };
        let id=self.next_change_id;
        self.changes.push(TrackedChange{
            id,range,before,after,author,kind,state:ChangeState::Pending,created_at_unix_ms,
        });
        Ok(id)
    }
    pub fn accept_change(&mut self,id:u64,buffer:&mut TextBuffer)->Result<(),ReviewError>{
        self.resolve_change(id,buffer,None)
    }
    pub fn reject_change(
        &mut self,
        id:u64,
        buffer:&mut TextBuffer,
        history:&mut TextHistory,
        timestamp:f64,
    )->Result<(),ReviewError>{
        self.resolve_change(id,buffer,Some((history,timestamp)))
    }
    fn resolve_change(
        &mut self,
        id:u64,
        buffer:&mut TextBuffer,
        reject:Option<(&mut TextHistory,f64)>,
    )->Result<(),ReviewError>{
        let index=self.changes.iter().position(|change|change.id==id)
            .ok_or(ReviewError::MissingChange)?;
        let change=self.changes[index].clone();
        if change.state!=ChangeState::Pending{return Err(ReviewError::StaleChange);}
        let current=buffer.slice(change.range.start..change.range.end)?;
        if current!=change.after{return Err(ReviewError::StaleChange);}
        if let Some((history,timestamp))=reject{
            history.apply(buffer,change.range.start..change.range.end,&change.before,timestamp)?;
            self.apply_edit(change.range,change.before.len(),Some(id));
            self.changes[index].state=ChangeState::Rejected;
        }else{
            self.changes[index].state=ChangeState::Accepted;
        }
        Ok(())
    }
    pub fn apply_edit(&mut self,range:TextRange,inserted_bytes:usize,exclude_change:Option<u64>){
        for comment in &mut self.comments{
            comment.range=shift_range(comment.range,range,inserted_bytes);
        }
        for change in &mut self.changes{
            if Some(change.id)==exclude_change{continue;}
            if change.range.start>=range.end{
                change.range=shift_range(change.range,range,inserted_bytes);
            }else if change.range.overlaps(range){
                change.range=TextRange{start:range.start,end:range.start};
                if change.state==ChangeState::Pending{change.state=ChangeState::Rejected;}
            }
        }
    }
    pub fn unresolved_comments(&self)->impl Iterator<Item=&CommentThread>{
        self.comments.iter().filter(|thread|!thread.resolved)
    }
    pub fn pending_changes(&self)->impl Iterator<Item=&TrackedChange>{
        self.changes.iter().filter(|change|change.state==ChangeState::Pending)
    }
    pub fn validate(&self,document_len:usize)->Result<(),ReviewError>{
        if self.comments.len()>MAX_COMMENT_THREADS||self.changes.len()>MAX_TRACKED_CHANGES{
            return Err(ReviewError::TooManyChanges);
        }
        for thread in &self.comments{
            if thread.range.start>thread.range.end||thread.range.end>document_len{
                return Err(ReviewError::InvalidRange);
            }
            validate_text(&thread.author)?;
            validate_text(&thread.body)?;
            if thread.replies.len()>MAX_REPLIES_PER_THREAD{return Err(ReviewError::TooManyReplies);}
        }
        for change in &self.changes{
            if change.range.start>change.range.end||change.range.end>document_len
                ||change.before.len()>MAX_REVIEW_TEXT_BYTES||change.after.len()>MAX_REVIEW_TEXT_BYTES{
                return Err(ReviewError::InvalidRange);
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn range(start:usize,end:usize)->TextRange{TextRange{start,end}}
    #[test]
    fn comment_threads_support_replies_and_resolution(){
        let mut store=ReviewStore::default();
        let id=store.add_comment(range(0,4),"Juri","Check this",1,10).unwrap();
        store.reply(id,"Reviewer","Looks good",2).unwrap();
        assert_eq!(store.comments[0].replies.len(),1);
        store.resolve_comment(id,true).unwrap();
        assert_eq!(store.unresolved_comments().count(),0);
    }
    #[test]
    fn comments_reject_empty_and_oversized_text(){
        let mut store=ReviewStore::default();
        assert_eq!(store.add_comment(range(0,1),"Author"," ",1,5),Err(ReviewError::EmptyComment));
        assert_eq!(store.add_comment(range(0,1),"Author","x".repeat(MAX_REVIEW_TEXT_BYTES+1),1,5),Err(ReviewError::TextTooLong));
    }
    #[test]
    fn comments_reject_ranges_outside_document(){
        let mut store=ReviewStore::default();
        assert_eq!(store.add_comment(range(1,8),"Author","Note",1,5),Err(ReviewError::InvalidRange));
    }
    #[test]
    fn tracked_changes_detect_insert_delete_and_replace(){
        let mut store=ReviewStore::default();
        assert_eq!(store.add_change(range(0,0),"","new","Author",1).unwrap(),1);
        assert_eq!(store.changes[0].kind,ChangeKind::Insert);
        assert_eq!(store.add_change(range(1,2),"old","","Author",2).unwrap(),2);
        assert_eq!(store.changes[1].kind,ChangeKind::Delete);
    }
    #[test]
    fn overlapping_pending_changes_are_rejected(){
        let mut store=ReviewStore::default();
        store.add_change(range(0,3),"abc","xyz","Author",1).unwrap();
        assert_eq!(store.add_change(range(2,4),"cd","ef","Author",2),Err(ReviewError::OverlappingChanges));
    }
    #[test]
    fn accepting_a_change_keeps_the_current_text(){
        let mut store=ReviewStore::default();
        let mut buffer=TextBuffer::new("new").unwrap();
        let id=store.add_change(range(0,3),"old","new","Author",1).unwrap();
        store.accept_change(id,&mut buffer).unwrap();
        assert_eq!(buffer.to_string(),"new");
        assert_eq!(store.changes[0].state,ChangeState::Accepted);
    }
    #[test]
    fn rejecting_a_change_restores_original_text_and_is_undoable(){
        let mut store=ReviewStore::default();
        let mut buffer=TextBuffer::new("new").unwrap();
        let mut history=TextHistory::default();
        let id=store.add_change(range(0,3),"old","new","Author",1).unwrap();
        store.reject_change(id,&mut buffer,&mut history,2.0).unwrap();
        assert_eq!(buffer.to_string(),"old");
        history.undo(&mut buffer).unwrap();
        assert_eq!(buffer.to_string(),"new");
    }
    #[test]
    fn rejecting_a_stale_change_does_not_mutate_document(){
        let mut store=ReviewStore::default();
        let mut buffer=TextBuffer::new("other").unwrap();
        let mut history=TextHistory::default();
        let id=store.add_change(range(0,3),"old","new","Author",1).unwrap();
        assert_eq!(store.reject_change(id,&mut buffer,&mut history,2.0),Err(ReviewError::StaleChange));
        assert_eq!(buffer.to_string(),"other");
    }
    #[test]
    fn external_edits_shift_comment_anchors(){
        let mut store=ReviewStore::default();
        store.add_comment(range(5,8),"Author","Note",1,20).unwrap();
        store.apply_edit(range(0,0),3,None);
        assert_eq!(store.comments[0].range,range(8,11));
    }
}
