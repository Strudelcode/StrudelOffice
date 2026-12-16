//! Shared command registry, shortcut resolution and command-palette state.
use std::collections::{BTreeMap,HashMap,HashSet};
pub const MAX_COMMANDS:usize=2_000;
pub const MAX_COMMAND_RECENTS:usize=32;
pub const MAX_QUERY_BYTES:usize=256;
#[derive(Debug,Clone,Copy,PartialEq,Eq,Hash,PartialOrd,Ord)]
pub enum CommandKey{Character(char),Enter,Escape,Tab,Space,Backspace,Delete,ArrowUp,ArrowDown,ArrowLeft,ArrowRight,Home,End,PageUp,PageDown,F(u8)}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Hash,Default)]
pub struct Modifiers{pub control:bool,pub shift:bool,pub alt:bool,pub command:bool}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Hash)]
pub struct KeyChord{pub key:CommandKey,pub modifiers:Modifiers}
impl KeyChord{
    pub fn validate(self)->Result<Self,CommandError>{
        if matches!(self.key,CommandKey::F(number) if !(1..=24).contains(&number)){return Err(CommandError::InvalidShortcut);}
        if self.modifiers==Modifiers::default()&&matches!(self.key,CommandKey::Character(_)){return Err(CommandError::InvalidShortcut);}
        Ok(self)
    }
}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Hash)]
pub enum CommandApp{Text,Sheets,Slides,Shared}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Hash)]
pub enum CommandCategory{File,Edit,View,Insert,Format,Review,Data,Window,Help}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct CommandDefinition{
    pub id:String,
    pub label:String,
    pub description:String,
    pub app:CommandApp,
    pub category:CommandCategory,
    pub shortcut:Option<KeyChord>,
    pub keywords:Vec<String>,
    pub enabled:bool,
    pub destructive:bool,
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum CommandError{InvalidId,InvalidLabel,DuplicateId,ShortcutConflict,InvalidShortcut,TooManyCommands,QueryTooLong,MissingCommand}
impl std::fmt::Display for CommandError{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        f.write_str(match self{
            Self::InvalidId=>"command ID is invalid",Self::InvalidLabel=>"command label is invalid",
            Self::DuplicateId=>"command ID already exists",Self::ShortcutConflict=>"shortcut is already assigned in this scope",
            Self::InvalidShortcut=>"keyboard shortcut is invalid",Self::TooManyCommands=>"command registry is full",
            Self::QueryTooLong=>"command search query is too long",Self::MissingCommand=>"command does not exist",
        })
    }
}
impl std::error::Error for CommandError{}
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct CommandRegistry{
    commands:BTreeMap<String,CommandDefinition>,
    shortcut_index:HashMap<(CommandApp,KeyChord),String>,
}
impl CommandRegistry{
    pub fn len(&self)->usize{self.commands.len()}
    pub fn is_empty(&self)->bool{self.commands.is_empty()}
    pub fn register(&mut self,command:CommandDefinition)->Result<(),CommandError>{
        if command.id.trim().is_empty()||command.id.len()>128||!command.id.bytes().all(|byte|byte.is_ascii_alphanumeric()||byte==b'.'||byte==b'-'||byte==b'_'){return Err(CommandError::InvalidId);}
        if command.label.trim().is_empty()||command.label.len()>128||command.description.len()>1024{return Err(CommandError::InvalidLabel);}
        if self.commands.contains_key(&command.id){return Err(CommandError::DuplicateId);}
        if self.commands.len()>=MAX_COMMANDS{return Err(CommandError::TooManyCommands);}
        if let Some(shortcut)=command.shortcut{
            shortcut.validate()?;
            if self.shortcut_index.contains_key(&(command.app,shortcut)){return Err(CommandError::ShortcutConflict);}
            self.shortcut_index.insert((command.app,shortcut),command.id.clone());
        }
        self.commands.insert(command.id.clone(),command);
        Ok(())
    }
    pub fn unregister(&mut self,id:&str)->bool{
        let Some(command)=self.commands.remove(id)else{return false;};
        if let Some(shortcut)=command.shortcut{self.shortcut_index.remove(&(command.app,shortcut));}
        true
    }
    pub fn get(&self,id:&str)->Option<&CommandDefinition>{self.commands.get(id)}
    pub fn set_enabled(&mut self,id:&str,enabled:bool)->Result<(),CommandError>{
        self.commands.get_mut(id).ok_or(CommandError::MissingCommand)?.enabled=enabled;
        Ok(())
    }
    pub fn resolve_shortcut(&self,app:CommandApp,chord:KeyChord)->Option<&CommandDefinition>{
        self.shortcut_index.get(&(app,chord)).and_then(|id|self.commands.get(id)).filter(|command|command.enabled)
            .or_else(||self.shortcut_index.get(&(CommandApp::Shared,chord)).and_then(|id|self.commands.get(id)).filter(|command|command.enabled))
    }
    pub fn iter(&self)->impl Iterator<Item=&CommandDefinition>{self.commands.values()}
    pub fn search(&self,query:&str,app:CommandApp)->Result<Vec<CommandMatch<'_>>,CommandError>{
        if query.len()>MAX_QUERY_BYTES{return Err(CommandError::QueryTooLong);}
        let query=query.trim().to_lowercase();
        let mut results=self.commands.values().filter(|command|command.enabled&&(command.app==app||command.app==CommandApp::Shared))
            .filter_map(|command|{
                let label=command.label.to_lowercase();
                let id=command.id.to_lowercase();
                let description=command.description.to_lowercase();
                let keywords=command.keywords.iter().any(|keyword|keyword.to_lowercase().contains(&query));
                let score=if query.is_empty(){Some(0)}else if label==query{Some(100)}
                    else if label.starts_with(&query){Some(80)}
                    else if label.contains(&query){Some(60)}
                    else if id.contains(&query){Some(40)}
                    else if description.contains(&query)||keywords{Some(20)}else{None};
                score.map(|score|CommandMatch{command,score})
            }).collect::<Vec<_>>();
        results.sort_by(|a,b|b.score.cmp(&a.score).then_with(||a.command.label.cmp(&b.command.label)));
        Ok(results)
    }
    pub fn validate_shortcuts(&self)->Result<(),CommandError>{
        let mut seen=HashSet::new();
        for command in self.commands.values(){if let Some(shortcut)=command.shortcut{if !seen.insert((command.app,shortcut)){return Err(CommandError::ShortcutConflict);}}}
        Ok(())
    }
}
#[derive(Debug,Clone,Copy)]
pub struct CommandMatch<'a>{pub command:&'a CommandDefinition,pub score:u8}
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct CommandPaletteState{
    pub open:bool,
    pub query:String,
    pub selected:usize,
    pub recent:Vec<String>,
}
impl CommandPaletteState{
    pub fn open(&mut self){self.open=true;self.query.clear();self.selected=0;}
    pub fn close(&mut self){self.open=false;self.query.clear();self.selected=0;}
    pub fn set_query(&mut self,query:impl Into<String>)->Result<(),CommandError>{
        let query=query.into();if query.len()>MAX_QUERY_BYTES{return Err(CommandError::QueryTooLong);}
        self.query=query;self.selected=0;Ok(())
    }
    pub fn move_selection(&mut self,delta:isize,result_count:usize){
        if result_count==0{self.selected=0;return;}
        let next=self.selected as isize+delta;
        self.selected=next.rem_euclid(result_count as isize) as usize;
    }
    pub fn selected_command<'a>(&self,results:&[CommandMatch<'a>])->Option<&'a CommandDefinition>{
        results.get(self.selected).map(|result|result.command)
    }
    pub fn record_execution(&mut self,id:&str){
        self.recent.retain(|entry|entry!=id);
        self.recent.insert(0,id.to_owned());
        self.recent.truncate(MAX_COMMAND_RECENTS);
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn shortcut(key:CommandKey)->KeyChord{KeyChord{key,modifiers:Modifiers{control:true,..Modifiers::default()}}}
    fn command(id:&str,label:&str,key:CommandKey)->CommandDefinition{
        CommandDefinition{id:id.into(),label:label.into(),description:String::new(),app:CommandApp::Text,category:CommandCategory::Edit,shortcut:Some(shortcut(key)),keywords:vec![],enabled:true,destructive:false}
    }
    #[test]fn registers_and_resolves_keyboard_shortcuts(){
        let mut registry=CommandRegistry::default();
        registry.register(command("text.save","Save",CommandKey::Character('s'))).unwrap();
        assert_eq!(registry.resolve_shortcut(CommandApp::Text,shortcut(CommandKey::Character('s'))).unwrap().id,"text.save");
    }
    #[test]fn rejects_duplicate_ids_and_conflicting_shortcuts(){
        let mut registry=CommandRegistry::default();
        registry.register(command("one","One",CommandKey::Character('a'))).unwrap();
        assert_eq!(registry.register(command("two","Two",CommandKey::Character('a'))),Err(CommandError::ShortcutConflict));
        assert_eq!(registry.register(command("one","Duplicate",CommandKey::Character('b'))),Err(CommandError::DuplicateId));
    }
    #[test]fn shared_shortcuts_are_available_to_each_app(){
        let mut registry=CommandRegistry::default();
        let mut shared=command("shared.undo","Undo",CommandKey::Character('z'));shared.app=CommandApp::Shared;
        registry.register(shared).unwrap();
        assert_eq!(registry.resolve_shortcut(CommandApp::Slides,shortcut(CommandKey::Character('z'))).unwrap().id,"shared.undo");
    }
    #[test]fn disabled_commands_do_not_resolve(){
        let mut registry=CommandRegistry::default();
        registry.register(command("text.save","Save",CommandKey::Character('s'))).unwrap();
        registry.set_enabled("text.save",false).unwrap();
        assert!(registry.resolve_shortcut(CommandApp::Text,shortcut(CommandKey::Character('s'))).is_none());
    }
    #[test]fn search_ranks_exact_and_prefix_matches_first(){
        let mut registry=CommandRegistry::default();
        registry.register(command("text.save","Save",CommandKey::Character('s'))).unwrap();
        registry.register(command("text.save_as","Save As",CommandKey::Character('a'))).unwrap();
        let results=registry.search("save",CommandApp::Text).unwrap();
        assert_eq!(results[0].command.id,"text.save");
    }
    #[test]fn command_palette_selection_wraps_and_tracks_recent_commands(){
        let mut palette=CommandPaletteState::default();palette.open();palette.move_selection(-1,3);
        assert_eq!(palette.selected,2);palette.record_execution("text.save");palette.record_execution("text.open");palette.record_execution("text.save");
        assert_eq!(palette.recent,vec!["text.save","text.open"]);
    }
    #[test]fn query_length_is_bounded(){
        let mut palette=CommandPaletteState::default();
        assert_eq!(palette.set_query("x".repeat(MAX_QUERY_BYTES+1)),Err(CommandError::QueryTooLong));
    }
    #[test]fn invalid_unmodified_character_shortcuts_are_rejected(){
        assert_eq!(KeyChord{key:CommandKey::Character('x'),modifiers:Modifiers::default()}.validate(),Err(CommandError::InvalidShortcut));
    }
}