//! Cross-module regression checks for the StrudelText foundations.
use super::navigation_model::*;
use super::semantic::*;
use super::style_system::*;
use super::workflow::*;

fn anchor(start:usize,end:usize,revision:u64)->TextAnchor{TextAnchor::new(start,end,revision).unwrap()}
fn paragraph(start:usize,end:usize,kind:ParagraphKind)->ParagraphSpan{ParagraphSpan{start,end,kind,style_id:None}}

#[test]
fn workflow_bookmarks_remain_unique_after_rename(){
 let mut state=WorkflowSnapshot::default();
 let first=state.add_bookmark("Introduction".into(),BookmarkKind::Heading,anchor(0,12,1)).unwrap();
 let second=state.add_bookmark("Conclusion".into(),BookmarkKind::Heading,anchor(80,90,1)).unwrap();
 state.rename_bookmark(first,"Start").unwrap();
 assert_eq!(state.rename_bookmark(second,"start"),Err(WorkflowError::DuplicateName));
 assert_eq!(state.bookmarks.len(),2);
}
#[test]
fn workflow_comment_lifecycle_is_explicit(){
 let mut state=WorkflowSnapshot::default();
 let id=state.add_comment("Editor".into(),"Please verify this".into(),anchor(4,9,2),100).unwrap();
 state.reply(id,"Author".into(),"I have checked it".into(),110).unwrap();
 state.set_comment_status(id,CommentStatus::Resolved,120).unwrap();
 assert_eq!(state.unresolved_comments().count(),0);
 assert_eq!(state.comments[0].replies.len(),1);
 assert_eq!(state.comments[0].updated_at,120);
}
#[test]
fn workflow_task_lifecycle_allows_reopen(){
 let mut state=WorkflowSnapshot::default();
 let id=state.add_task("Review sources".into(),String::new(),Some(anchor(0,4,1))).unwrap();
 state.transition_task(id,TaskState::InProgress).unwrap();
 state.transition_task(id,TaskState::Done).unwrap();
 state.transition_task(id,TaskState::Open).unwrap();
 assert_eq!(state.tasks[0].state,TaskState::Open);
}
#[test]
fn workflow_history_is_bounded(){
 let mut state=WorkflowSnapshot::default();
 let mut history=WorkflowHistory::new(2);
 for index in 0..5{
  history.checkpoint(&state);
  state.add_task(format!("Task {index}"),String::new(),None).unwrap();
 }
 assert_eq!(history.undo_depth(),2);
}
#[test]
fn anchor_rebase_preserves_utf8_byte_boundaries(){
 let original=anchor(4,8,1);
 let rebased=rebase_anchor(original,&[TextEdit{start:0,deleted:0,inserted:3}],2).unwrap();
 assert_eq!((rebased.start,rebased.end),(7,11));
}
#[test]
fn anchor_rebase_rejects_overlapping_edits(){
 let result=rebase_anchor(anchor(10,20,1),&[
  TextEdit{start:2,deleted:5,inserted:0},
  TextEdit{start:4,deleted:2,inserted:1},
 ],2);
 assert_eq!(result,Err(WorkflowError::InvalidRange));
}
#[test]
fn workflow_index_is_case_insensitive(){
 let mut state=WorkflowSnapshot::default();
 let id=state.add_bookmark("Chapter One".into(),BookmarkKind::Heading,anchor(0,1,1)).unwrap();
 let index=WorkflowIndex::rebuild(&state);
 assert_eq!(index.bookmark_by_name("chapter one"),Some(id));
}
#[test]
fn semantic_outline_ignores_body_paragraphs(){
 let source="Overview\nA paragraph\nDetails";
 let spans=vec![
  paragraph(0,8,ParagraphKind::Heading(1)),
  paragraph(9,20,ParagraphKind::Body),
  paragraph(21,28,ParagraphKind::Heading(2)),
 ];
 let outline=build_outline(source,&spans).unwrap();
 assert_eq!(outline.len(),2);
 assert_eq!(outline[1].parent,Some(0));
}
#[test]
fn semantic_outline_reports_missing_level(){
 let source="One\nThree";
 let spans=vec![paragraph(0,3,ParagraphKind::Heading(1)),paragraph(4,9,ParagraphKind::Heading(3))];
 let issues=analyze(source,&spans,100).unwrap();
 assert!(issues.iter().any(|issue|issue.code==SemanticIssueCode::SkippedHeadingLevel));
}
#[test]
fn semantic_statistics_reject_zero_reading_speed(){
 assert_eq!(statistics("hello",&[],0,100),Err(SemanticError::InvalidReadingSpeed));
}
#[test]
fn navigation_tree_keeps_stable_node_ids(){
 let mut tree=NavigationTree::default();
 tree.insert(NavigationNode{id:NodeId(5),kind:NodeKind::Bookmark,label:"Start".into(),start:10,end:15,parent:None}).unwrap();
 assert_eq!(tree.get(NodeId(5)).unwrap().label,"Start");
 assert!(tree.validate().is_ok());
}
#[test]
fn navigation_tree_rejects_child_outside_parent(){
 let mut tree=NavigationTree::default();
 tree.insert(NavigationNode{id:NodeId(1),kind:NodeKind::Heading(1),label:"Parent".into(),start:10,end:20,parent:None}).unwrap();
 let result=tree.insert(NavigationNode{id:NodeId(2),kind:NodeKind::Bookmark,label:"Child".into(),start:19,end:25,parent:Some(NodeId(1))});
 assert_eq!(result,Err(NavigationError::InvalidHierarchy));
}
#[test]
fn style_resolution_uses_nearest_override(){
 let mut catalog=StyleCatalog::default();
 let mut base=TextStyle{id:1,name:"Base".into(),based_on:None,character:CharacterFormat::default(),paragraph:ParagraphFormat::default(),builtin:false};
 base.character.bold=Some(true);
 catalog.insert(base).unwrap();
 let mut child=TextStyle{id:2,name:"Emphasis".into(),based_on:Some(1),character:CharacterFormat::default(),paragraph:ParagraphFormat::default(),builtin:false};
 child.character.bold=Some(false);
 catalog.insert(child).unwrap();
 assert_eq!(catalog.resolve(2).unwrap().character.bold,Some(false));
}
#[test]
fn style_catalog_rejects_duplicate_names(){
 let mut catalog=StyleCatalog::default();
 let make=|id,name:&str|TextStyle{id,name:name.into(),based_on:None,character:CharacterFormat::default(),paragraph:ParagraphFormat::default(),builtin:false};
 catalog.insert(make(1,"Normal")).unwrap();
 assert_eq!(catalog.insert(make(2,"normal")),Err(StyleError::DuplicateName));
}
