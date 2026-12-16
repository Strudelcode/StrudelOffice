use super::speaker_notes::{parse_notes,NotesOptions,NoteBlock};
#[test]
fn matrix_case_0000() {
    let source = format!("Slide 0 content\n[pause:100]\n[cue:Advance 0]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 100 });
    assert!(parsed.estimated_speech_ms >= 100);
}

#[test]
fn matrix_case_0001() {
    let source = format!("Slide 1 content\n[pause:101]\n[cue:Advance 1]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 101 });
    assert!(parsed.estimated_speech_ms >= 101);
}

#[test]
fn matrix_case_0002() {
    let source = format!("Slide 2 content\n[pause:102]\n[cue:Advance 2]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 102 });
    assert!(parsed.estimated_speech_ms >= 102);
}

#[test]
fn matrix_case_0003() {
    let source = format!("Slide 3 content\n[pause:103]\n[cue:Advance 3]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 103 });
    assert!(parsed.estimated_speech_ms >= 103);
}

#[test]
fn matrix_case_0004() {
    let source = format!("Slide 4 content\n[pause:104]\n[cue:Advance 4]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 104 });
    assert!(parsed.estimated_speech_ms >= 104);
}

#[test]
fn matrix_case_0005() {
    let source = format!("Slide 5 content\n[pause:105]\n[cue:Advance 5]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 105 });
    assert!(parsed.estimated_speech_ms >= 105);
}

#[test]
fn matrix_case_0006() {
    let source = format!("Slide 6 content\n[pause:106]\n[cue:Advance 6]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 106 });
    assert!(parsed.estimated_speech_ms >= 106);
}

#[test]
fn matrix_case_0007() {
    let source = format!("Slide 7 content\n[pause:107]\n[cue:Advance 7]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 107 });
    assert!(parsed.estimated_speech_ms >= 107);
}

#[test]
fn matrix_case_0008() {
    let source = format!("Slide 8 content\n[pause:108]\n[cue:Advance 8]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 108 });
    assert!(parsed.estimated_speech_ms >= 108);
}

#[test]
fn matrix_case_0009() {
    let source = format!("Slide 9 content\n[pause:109]\n[cue:Advance 9]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 109 });
    assert!(parsed.estimated_speech_ms >= 109);
}

#[test]
fn matrix_case_0010() {
    let source = format!("Slide 10 content\n[pause:110]\n[cue:Advance 10]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 110 });
    assert!(parsed.estimated_speech_ms >= 110);
}

#[test]
fn matrix_case_0011() {
    let source = format!("Slide 11 content\n[pause:111]\n[cue:Advance 11]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 111 });
    assert!(parsed.estimated_speech_ms >= 111);
}

#[test]
fn matrix_case_0012() {
    let source = format!("Slide 12 content\n[pause:112]\n[cue:Advance 12]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 112 });
    assert!(parsed.estimated_speech_ms >= 112);
}

#[test]
fn matrix_case_0013() {
    let source = format!("Slide 13 content\n[pause:113]\n[cue:Advance 13]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 113 });
    assert!(parsed.estimated_speech_ms >= 113);
}

#[test]
fn matrix_case_0014() {
    let source = format!("Slide 14 content\n[pause:114]\n[cue:Advance 14]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 114 });
    assert!(parsed.estimated_speech_ms >= 114);
}

#[test]
fn matrix_case_0015() {
    let source = format!("Slide 15 content\n[pause:115]\n[cue:Advance 15]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 115 });
    assert!(parsed.estimated_speech_ms >= 115);
}

#[test]
fn matrix_case_0016() {
    let source = format!("Slide 16 content\n[pause:116]\n[cue:Advance 16]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 116 });
    assert!(parsed.estimated_speech_ms >= 116);
}

#[test]
fn matrix_case_0017() {
    let source = format!("Slide 17 content\n[pause:117]\n[cue:Advance 17]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 117 });
    assert!(parsed.estimated_speech_ms >= 117);
}

#[test]
fn matrix_case_0018() {
    let source = format!("Slide 18 content\n[pause:118]\n[cue:Advance 18]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 118 });
    assert!(parsed.estimated_speech_ms >= 118);
}

#[test]
fn matrix_case_0019() {
    let source = format!("Slide 19 content\n[pause:119]\n[cue:Advance 19]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 119 });
    assert!(parsed.estimated_speech_ms >= 119);
}

#[test]
fn matrix_case_0020() {
    let source = format!("Slide 20 content\n[pause:120]\n[cue:Advance 20]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 120 });
    assert!(parsed.estimated_speech_ms >= 120);
}

#[test]
fn matrix_case_0021() {
    let source = format!("Slide 21 content\n[pause:121]\n[cue:Advance 21]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 121 });
    assert!(parsed.estimated_speech_ms >= 121);
}

#[test]
fn matrix_case_0022() {
    let source = format!("Slide 22 content\n[pause:122]\n[cue:Advance 22]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 122 });
    assert!(parsed.estimated_speech_ms >= 122);
}

#[test]
fn matrix_case_0023() {
    let source = format!("Slide 23 content\n[pause:123]\n[cue:Advance 23]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 123 });
    assert!(parsed.estimated_speech_ms >= 123);
}

#[test]
fn matrix_case_0024() {
    let source = format!("Slide 24 content\n[pause:124]\n[cue:Advance 24]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 124 });
    assert!(parsed.estimated_speech_ms >= 124);
}

#[test]
fn matrix_case_0025() {
    let source = format!("Slide 25 content\n[pause:125]\n[cue:Advance 25]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 125 });
    assert!(parsed.estimated_speech_ms >= 125);
}

#[test]
fn matrix_case_0026() {
    let source = format!("Slide 26 content\n[pause:126]\n[cue:Advance 26]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 126 });
    assert!(parsed.estimated_speech_ms >= 126);
}

#[test]
fn matrix_case_0027() {
    let source = format!("Slide 27 content\n[pause:127]\n[cue:Advance 27]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 127 });
    assert!(parsed.estimated_speech_ms >= 127);
}

#[test]
fn matrix_case_0028() {
    let source = format!("Slide 28 content\n[pause:128]\n[cue:Advance 28]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 128 });
    assert!(parsed.estimated_speech_ms >= 128);
}

#[test]
fn matrix_case_0029() {
    let source = format!("Slide 29 content\n[pause:129]\n[cue:Advance 29]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 129 });
    assert!(parsed.estimated_speech_ms >= 129);
}

#[test]
fn matrix_case_0030() {
    let source = format!("Slide 30 content\n[pause:130]\n[cue:Advance 30]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 130 });
    assert!(parsed.estimated_speech_ms >= 130);
}

#[test]
fn matrix_case_0031() {
    let source = format!("Slide 31 content\n[pause:131]\n[cue:Advance 31]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 131 });
    assert!(parsed.estimated_speech_ms >= 131);
}

#[test]
fn matrix_case_0032() {
    let source = format!("Slide 32 content\n[pause:132]\n[cue:Advance 32]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 132 });
    assert!(parsed.estimated_speech_ms >= 132);
}

#[test]
fn matrix_case_0033() {
    let source = format!("Slide 33 content\n[pause:133]\n[cue:Advance 33]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 133 });
    assert!(parsed.estimated_speech_ms >= 133);
}

#[test]
fn matrix_case_0034() {
    let source = format!("Slide 34 content\n[pause:134]\n[cue:Advance 34]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 134 });
    assert!(parsed.estimated_speech_ms >= 134);
}

#[test]
fn matrix_case_0035() {
    let source = format!("Slide 35 content\n[pause:135]\n[cue:Advance 35]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 135 });
    assert!(parsed.estimated_speech_ms >= 135);
}

#[test]
fn matrix_case_0036() {
    let source = format!("Slide 36 content\n[pause:136]\n[cue:Advance 36]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 136 });
    assert!(parsed.estimated_speech_ms >= 136);
}

#[test]
fn matrix_case_0037() {
    let source = format!("Slide 37 content\n[pause:137]\n[cue:Advance 37]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 137 });
    assert!(parsed.estimated_speech_ms >= 137);
}

#[test]
fn matrix_case_0038() {
    let source = format!("Slide 38 content\n[pause:138]\n[cue:Advance 38]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 138 });
    assert!(parsed.estimated_speech_ms >= 138);
}

#[test]
fn matrix_case_0039() {
    let source = format!("Slide 39 content\n[pause:139]\n[cue:Advance 39]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 139 });
    assert!(parsed.estimated_speech_ms >= 139);
}

#[test]
fn matrix_case_0040() {
    let source = format!("Slide 40 content\n[pause:140]\n[cue:Advance 40]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 140 });
    assert!(parsed.estimated_speech_ms >= 140);
}

#[test]
fn matrix_case_0041() {
    let source = format!("Slide 41 content\n[pause:141]\n[cue:Advance 41]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 141 });
    assert!(parsed.estimated_speech_ms >= 141);
}

#[test]
fn matrix_case_0042() {
    let source = format!("Slide 42 content\n[pause:142]\n[cue:Advance 42]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 142 });
    assert!(parsed.estimated_speech_ms >= 142);
}

#[test]
fn matrix_case_0043() {
    let source = format!("Slide 43 content\n[pause:143]\n[cue:Advance 43]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 143 });
    assert!(parsed.estimated_speech_ms >= 143);
}

#[test]
fn matrix_case_0044() {
    let source = format!("Slide 44 content\n[pause:144]\n[cue:Advance 44]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 144 });
    assert!(parsed.estimated_speech_ms >= 144);
}

#[test]
fn matrix_case_0045() {
    let source = format!("Slide 45 content\n[pause:145]\n[cue:Advance 45]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 145 });
    assert!(parsed.estimated_speech_ms >= 145);
}

#[test]
fn matrix_case_0046() {
    let source = format!("Slide 46 content\n[pause:146]\n[cue:Advance 46]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 146 });
    assert!(parsed.estimated_speech_ms >= 146);
}

#[test]
fn matrix_case_0047() {
    let source = format!("Slide 47 content\n[pause:147]\n[cue:Advance 47]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 147 });
    assert!(parsed.estimated_speech_ms >= 147);
}

#[test]
fn matrix_case_0048() {
    let source = format!("Slide 48 content\n[pause:148]\n[cue:Advance 48]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 148 });
    assert!(parsed.estimated_speech_ms >= 148);
}

#[test]
fn matrix_case_0049() {
    let source = format!("Slide 49 content\n[pause:149]\n[cue:Advance 49]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 149 });
    assert!(parsed.estimated_speech_ms >= 149);
}

#[test]
fn matrix_case_0050() {
    let source = format!("Slide 50 content\n[pause:150]\n[cue:Advance 50]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 150 });
    assert!(parsed.estimated_speech_ms >= 150);
}

#[test]
fn matrix_case_0051() {
    let source = format!("Slide 51 content\n[pause:151]\n[cue:Advance 51]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 151 });
    assert!(parsed.estimated_speech_ms >= 151);
}

#[test]
fn matrix_case_0052() {
    let source = format!("Slide 52 content\n[pause:152]\n[cue:Advance 52]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 152 });
    assert!(parsed.estimated_speech_ms >= 152);
}

#[test]
fn matrix_case_0053() {
    let source = format!("Slide 53 content\n[pause:153]\n[cue:Advance 53]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 153 });
    assert!(parsed.estimated_speech_ms >= 153);
}

#[test]
fn matrix_case_0054() {
    let source = format!("Slide 54 content\n[pause:154]\n[cue:Advance 54]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 154 });
    assert!(parsed.estimated_speech_ms >= 154);
}

#[test]
fn matrix_case_0055() {
    let source = format!("Slide 55 content\n[pause:155]\n[cue:Advance 55]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 155 });
    assert!(parsed.estimated_speech_ms >= 155);
}

#[test]
fn matrix_case_0056() {
    let source = format!("Slide 56 content\n[pause:156]\n[cue:Advance 56]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 156 });
    assert!(parsed.estimated_speech_ms >= 156);
}

#[test]
fn matrix_case_0057() {
    let source = format!("Slide 57 content\n[pause:157]\n[cue:Advance 57]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 157 });
    assert!(parsed.estimated_speech_ms >= 157);
}

#[test]
fn matrix_case_0058() {
    let source = format!("Slide 58 content\n[pause:158]\n[cue:Advance 58]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 158 });
    assert!(parsed.estimated_speech_ms >= 158);
}

#[test]
fn matrix_case_0059() {
    let source = format!("Slide 59 content\n[pause:159]\n[cue:Advance 59]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 159 });
    assert!(parsed.estimated_speech_ms >= 159);
}

#[test]
fn matrix_case_0060() {
    let source = format!("Slide 60 content\n[pause:160]\n[cue:Advance 60]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 160 });
    assert!(parsed.estimated_speech_ms >= 160);
}

#[test]
fn matrix_case_0061() {
    let source = format!("Slide 61 content\n[pause:161]\n[cue:Advance 61]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 161 });
    assert!(parsed.estimated_speech_ms >= 161);
}

#[test]
fn matrix_case_0062() {
    let source = format!("Slide 62 content\n[pause:162]\n[cue:Advance 62]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 162 });
    assert!(parsed.estimated_speech_ms >= 162);
}

#[test]
fn matrix_case_0063() {
    let source = format!("Slide 63 content\n[pause:163]\n[cue:Advance 63]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 163 });
    assert!(parsed.estimated_speech_ms >= 163);
}

#[test]
fn matrix_case_0064() {
    let source = format!("Slide 64 content\n[pause:164]\n[cue:Advance 64]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 164 });
    assert!(parsed.estimated_speech_ms >= 164);
}

#[test]
fn matrix_case_0065() {
    let source = format!("Slide 65 content\n[pause:165]\n[cue:Advance 65]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 165 });
    assert!(parsed.estimated_speech_ms >= 165);
}

#[test]
fn matrix_case_0066() {
    let source = format!("Slide 66 content\n[pause:166]\n[cue:Advance 66]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 166 });
    assert!(parsed.estimated_speech_ms >= 166);
}

#[test]
fn matrix_case_0067() {
    let source = format!("Slide 67 content\n[pause:167]\n[cue:Advance 67]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 167 });
    assert!(parsed.estimated_speech_ms >= 167);
}

#[test]
fn matrix_case_0068() {
    let source = format!("Slide 68 content\n[pause:168]\n[cue:Advance 68]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 168 });
    assert!(parsed.estimated_speech_ms >= 168);
}

#[test]
fn matrix_case_0069() {
    let source = format!("Slide 69 content\n[pause:169]\n[cue:Advance 69]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 169 });
    assert!(parsed.estimated_speech_ms >= 169);
}

#[test]
fn matrix_case_0070() {
    let source = format!("Slide 70 content\n[pause:170]\n[cue:Advance 70]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 170 });
    assert!(parsed.estimated_speech_ms >= 170);
}

#[test]
fn matrix_case_0071() {
    let source = format!("Slide 71 content\n[pause:171]\n[cue:Advance 71]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 171 });
    assert!(parsed.estimated_speech_ms >= 171);
}

#[test]
fn matrix_case_0072() {
    let source = format!("Slide 72 content\n[pause:172]\n[cue:Advance 72]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 172 });
    assert!(parsed.estimated_speech_ms >= 172);
}

#[test]
fn matrix_case_0073() {
    let source = format!("Slide 73 content\n[pause:173]\n[cue:Advance 73]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 173 });
    assert!(parsed.estimated_speech_ms >= 173);
}

#[test]
fn matrix_case_0074() {
    let source = format!("Slide 74 content\n[pause:174]\n[cue:Advance 74]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 174 });
    assert!(parsed.estimated_speech_ms >= 174);
}

#[test]
fn matrix_case_0075() {
    let source = format!("Slide 75 content\n[pause:175]\n[cue:Advance 75]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 175 });
    assert!(parsed.estimated_speech_ms >= 175);
}

#[test]
fn matrix_case_0076() {
    let source = format!("Slide 76 content\n[pause:176]\n[cue:Advance 76]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 176 });
    assert!(parsed.estimated_speech_ms >= 176);
}

#[test]
fn matrix_case_0077() {
    let source = format!("Slide 77 content\n[pause:177]\n[cue:Advance 77]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 177 });
    assert!(parsed.estimated_speech_ms >= 177);
}

#[test]
fn matrix_case_0078() {
    let source = format!("Slide 78 content\n[pause:178]\n[cue:Advance 78]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 178 });
    assert!(parsed.estimated_speech_ms >= 178);
}

#[test]
fn matrix_case_0079() {
    let source = format!("Slide 79 content\n[pause:179]\n[cue:Advance 79]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 179 });
    assert!(parsed.estimated_speech_ms >= 179);
}

#[test]
fn matrix_case_0080() {
    let source = format!("Slide 80 content\n[pause:180]\n[cue:Advance 80]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 180 });
    assert!(parsed.estimated_speech_ms >= 180);
}

#[test]
fn matrix_case_0081() {
    let source = format!("Slide 81 content\n[pause:181]\n[cue:Advance 81]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 181 });
    assert!(parsed.estimated_speech_ms >= 181);
}

#[test]
fn matrix_case_0082() {
    let source = format!("Slide 82 content\n[pause:182]\n[cue:Advance 82]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 182 });
    assert!(parsed.estimated_speech_ms >= 182);
}

#[test]
fn matrix_case_0083() {
    let source = format!("Slide 83 content\n[pause:183]\n[cue:Advance 83]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 183 });
    assert!(parsed.estimated_speech_ms >= 183);
}

#[test]
fn matrix_case_0084() {
    let source = format!("Slide 84 content\n[pause:184]\n[cue:Advance 84]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 184 });
    assert!(parsed.estimated_speech_ms >= 184);
}

#[test]
fn matrix_case_0085() {
    let source = format!("Slide 85 content\n[pause:185]\n[cue:Advance 85]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 185 });
    assert!(parsed.estimated_speech_ms >= 185);
}

#[test]
fn matrix_case_0086() {
    let source = format!("Slide 86 content\n[pause:186]\n[cue:Advance 86]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 186 });
    assert!(parsed.estimated_speech_ms >= 186);
}

#[test]
fn matrix_case_0087() {
    let source = format!("Slide 87 content\n[pause:187]\n[cue:Advance 87]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 187 });
    assert!(parsed.estimated_speech_ms >= 187);
}

#[test]
fn matrix_case_0088() {
    let source = format!("Slide 88 content\n[pause:188]\n[cue:Advance 88]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 188 });
    assert!(parsed.estimated_speech_ms >= 188);
}

#[test]
fn matrix_case_0089() {
    let source = format!("Slide 89 content\n[pause:189]\n[cue:Advance 89]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 189 });
    assert!(parsed.estimated_speech_ms >= 189);
}

#[test]
fn matrix_case_0090() {
    let source = format!("Slide 90 content\n[pause:190]\n[cue:Advance 90]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 190 });
    assert!(parsed.estimated_speech_ms >= 190);
}

#[test]
fn matrix_case_0091() {
    let source = format!("Slide 91 content\n[pause:191]\n[cue:Advance 91]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 191 });
    assert!(parsed.estimated_speech_ms >= 191);
}

#[test]
fn matrix_case_0092() {
    let source = format!("Slide 92 content\n[pause:192]\n[cue:Advance 92]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 192 });
    assert!(parsed.estimated_speech_ms >= 192);
}

#[test]
fn matrix_case_0093() {
    let source = format!("Slide 93 content\n[pause:193]\n[cue:Advance 93]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 193 });
    assert!(parsed.estimated_speech_ms >= 193);
}

#[test]
fn matrix_case_0094() {
    let source = format!("Slide 94 content\n[pause:194]\n[cue:Advance 94]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 194 });
    assert!(parsed.estimated_speech_ms >= 194);
}

#[test]
fn matrix_case_0095() {
    let source = format!("Slide 95 content\n[pause:195]\n[cue:Advance 95]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 195 });
    assert!(parsed.estimated_speech_ms >= 195);
}

#[test]
fn matrix_case_0096() {
    let source = format!("Slide 96 content\n[pause:196]\n[cue:Advance 96]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 196 });
    assert!(parsed.estimated_speech_ms >= 196);
}

#[test]
fn matrix_case_0097() {
    let source = format!("Slide 97 content\n[pause:197]\n[cue:Advance 97]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 197 });
    assert!(parsed.estimated_speech_ms >= 197);
}

#[test]
fn matrix_case_0098() {
    let source = format!("Slide 98 content\n[pause:198]\n[cue:Advance 98]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 198 });
    assert!(parsed.estimated_speech_ms >= 198);
}

#[test]
fn matrix_case_0099() {
    let source = format!("Slide 99 content\n[pause:199]\n[cue:Advance 99]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 199 });
    assert!(parsed.estimated_speech_ms >= 199);
}

#[test]
fn matrix_case_0100() {
    let source = format!("Slide 100 content\n[pause:200]\n[cue:Advance 100]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 200 });
    assert!(parsed.estimated_speech_ms >= 200);
}

#[test]
fn matrix_case_0101() {
    let source = format!("Slide 101 content\n[pause:201]\n[cue:Advance 101]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 201 });
    assert!(parsed.estimated_speech_ms >= 201);
}

#[test]
fn matrix_case_0102() {
    let source = format!("Slide 102 content\n[pause:202]\n[cue:Advance 102]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 202 });
    assert!(parsed.estimated_speech_ms >= 202);
}

#[test]
fn matrix_case_0103() {
    let source = format!("Slide 103 content\n[pause:203]\n[cue:Advance 103]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 203 });
    assert!(parsed.estimated_speech_ms >= 203);
}

#[test]
fn matrix_case_0104() {
    let source = format!("Slide 104 content\n[pause:204]\n[cue:Advance 104]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 204 });
    assert!(parsed.estimated_speech_ms >= 204);
}

#[test]
fn matrix_case_0105() {
    let source = format!("Slide 105 content\n[pause:205]\n[cue:Advance 105]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 205 });
    assert!(parsed.estimated_speech_ms >= 205);
}

#[test]
fn matrix_case_0106() {
    let source = format!("Slide 106 content\n[pause:206]\n[cue:Advance 106]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 206 });
    assert!(parsed.estimated_speech_ms >= 206);
}

#[test]
fn matrix_case_0107() {
    let source = format!("Slide 107 content\n[pause:207]\n[cue:Advance 107]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 207 });
    assert!(parsed.estimated_speech_ms >= 207);
}

#[test]
fn matrix_case_0108() {
    let source = format!("Slide 108 content\n[pause:208]\n[cue:Advance 108]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 208 });
    assert!(parsed.estimated_speech_ms >= 208);
}

#[test]
fn matrix_case_0109() {
    let source = format!("Slide 109 content\n[pause:209]\n[cue:Advance 109]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 209 });
    assert!(parsed.estimated_speech_ms >= 209);
}

#[test]
fn matrix_case_0110() {
    let source = format!("Slide 110 content\n[pause:210]\n[cue:Advance 110]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 210 });
    assert!(parsed.estimated_speech_ms >= 210);
}

#[test]
fn matrix_case_0111() {
    let source = format!("Slide 111 content\n[pause:211]\n[cue:Advance 111]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 211 });
    assert!(parsed.estimated_speech_ms >= 211);
}

#[test]
fn matrix_case_0112() {
    let source = format!("Slide 112 content\n[pause:212]\n[cue:Advance 112]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 212 });
    assert!(parsed.estimated_speech_ms >= 212);
}

#[test]
fn matrix_case_0113() {
    let source = format!("Slide 113 content\n[pause:213]\n[cue:Advance 113]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 213 });
    assert!(parsed.estimated_speech_ms >= 213);
}

#[test]
fn matrix_case_0114() {
    let source = format!("Slide 114 content\n[pause:214]\n[cue:Advance 114]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 214 });
    assert!(parsed.estimated_speech_ms >= 214);
}

#[test]
fn matrix_case_0115() {
    let source = format!("Slide 115 content\n[pause:215]\n[cue:Advance 115]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 215 });
    assert!(parsed.estimated_speech_ms >= 215);
}

#[test]
fn matrix_case_0116() {
    let source = format!("Slide 116 content\n[pause:216]\n[cue:Advance 116]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 216 });
    assert!(parsed.estimated_speech_ms >= 216);
}

#[test]
fn matrix_case_0117() {
    let source = format!("Slide 117 content\n[pause:217]\n[cue:Advance 117]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 217 });
    assert!(parsed.estimated_speech_ms >= 217);
}

#[test]
fn matrix_case_0118() {
    let source = format!("Slide 118 content\n[pause:218]\n[cue:Advance 118]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 218 });
    assert!(parsed.estimated_speech_ms >= 218);
}

#[test]
fn matrix_case_0119() {
    let source = format!("Slide 119 content\n[pause:219]\n[cue:Advance 119]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 219 });
    assert!(parsed.estimated_speech_ms >= 219);
}

#[test]
fn matrix_case_0120() {
    let source = format!("Slide 120 content\n[pause:220]\n[cue:Advance 120]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 220 });
    assert!(parsed.estimated_speech_ms >= 220);
}

#[test]
fn matrix_case_0121() {
    let source = format!("Slide 121 content\n[pause:221]\n[cue:Advance 121]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 221 });
    assert!(parsed.estimated_speech_ms >= 221);
}

#[test]
fn matrix_case_0122() {
    let source = format!("Slide 122 content\n[pause:222]\n[cue:Advance 122]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 222 });
    assert!(parsed.estimated_speech_ms >= 222);
}

#[test]
fn matrix_case_0123() {
    let source = format!("Slide 123 content\n[pause:223]\n[cue:Advance 123]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 223 });
    assert!(parsed.estimated_speech_ms >= 223);
}

#[test]
fn matrix_case_0124() {
    let source = format!("Slide 124 content\n[pause:224]\n[cue:Advance 124]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 224 });
    assert!(parsed.estimated_speech_ms >= 224);
}

#[test]
fn matrix_case_0125() {
    let source = format!("Slide 125 content\n[pause:225]\n[cue:Advance 125]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 225 });
    assert!(parsed.estimated_speech_ms >= 225);
}

#[test]
fn matrix_case_0126() {
    let source = format!("Slide 126 content\n[pause:226]\n[cue:Advance 126]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 226 });
    assert!(parsed.estimated_speech_ms >= 226);
}

#[test]
fn matrix_case_0127() {
    let source = format!("Slide 127 content\n[pause:227]\n[cue:Advance 127]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 227 });
    assert!(parsed.estimated_speech_ms >= 227);
}

#[test]
fn matrix_case_0128() {
    let source = format!("Slide 128 content\n[pause:228]\n[cue:Advance 128]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 228 });
    assert!(parsed.estimated_speech_ms >= 228);
}

#[test]
fn matrix_case_0129() {
    let source = format!("Slide 129 content\n[pause:229]\n[cue:Advance 129]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 229 });
    assert!(parsed.estimated_speech_ms >= 229);
}

#[test]
fn matrix_case_0130() {
    let source = format!("Slide 130 content\n[pause:230]\n[cue:Advance 130]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 230 });
    assert!(parsed.estimated_speech_ms >= 230);
}

#[test]
fn matrix_case_0131() {
    let source = format!("Slide 131 content\n[pause:231]\n[cue:Advance 131]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 231 });
    assert!(parsed.estimated_speech_ms >= 231);
}

#[test]
fn matrix_case_0132() {
    let source = format!("Slide 132 content\n[pause:232]\n[cue:Advance 132]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 232 });
    assert!(parsed.estimated_speech_ms >= 232);
}

#[test]
fn matrix_case_0133() {
    let source = format!("Slide 133 content\n[pause:233]\n[cue:Advance 133]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 233 });
    assert!(parsed.estimated_speech_ms >= 233);
}

#[test]
fn matrix_case_0134() {
    let source = format!("Slide 134 content\n[pause:234]\n[cue:Advance 134]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 234 });
    assert!(parsed.estimated_speech_ms >= 234);
}

#[test]
fn matrix_case_0135() {
    let source = format!("Slide 135 content\n[pause:235]\n[cue:Advance 135]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 235 });
    assert!(parsed.estimated_speech_ms >= 235);
}

#[test]
fn matrix_case_0136() {
    let source = format!("Slide 136 content\n[pause:236]\n[cue:Advance 136]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 236 });
    assert!(parsed.estimated_speech_ms >= 236);
}

#[test]
fn matrix_case_0137() {
    let source = format!("Slide 137 content\n[pause:237]\n[cue:Advance 137]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 237 });
    assert!(parsed.estimated_speech_ms >= 237);
}

#[test]
fn matrix_case_0138() {
    let source = format!("Slide 138 content\n[pause:238]\n[cue:Advance 138]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 238 });
    assert!(parsed.estimated_speech_ms >= 238);
}

#[test]
fn matrix_case_0139() {
    let source = format!("Slide 139 content\n[pause:239]\n[cue:Advance 139]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 239 });
    assert!(parsed.estimated_speech_ms >= 239);
}

#[test]
fn matrix_case_0140() {
    let source = format!("Slide 140 content\n[pause:240]\n[cue:Advance 140]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 240 });
    assert!(parsed.estimated_speech_ms >= 240);
}

#[test]
fn matrix_case_0141() {
    let source = format!("Slide 141 content\n[pause:241]\n[cue:Advance 141]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 241 });
    assert!(parsed.estimated_speech_ms >= 241);
}

#[test]
fn matrix_case_0142() {
    let source = format!("Slide 142 content\n[pause:242]\n[cue:Advance 142]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 242 });
    assert!(parsed.estimated_speech_ms >= 242);
}

#[test]
fn matrix_case_0143() {
    let source = format!("Slide 143 content\n[pause:243]\n[cue:Advance 143]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 243 });
    assert!(parsed.estimated_speech_ms >= 243);
}

#[test]
fn matrix_case_0144() {
    let source = format!("Slide 144 content\n[pause:244]\n[cue:Advance 144]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 244 });
    assert!(parsed.estimated_speech_ms >= 244);
}

#[test]
fn matrix_case_0145() {
    let source = format!("Slide 145 content\n[pause:245]\n[cue:Advance 145]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 245 });
    assert!(parsed.estimated_speech_ms >= 245);
}

#[test]
fn matrix_case_0146() {
    let source = format!("Slide 146 content\n[pause:246]\n[cue:Advance 146]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 246 });
    assert!(parsed.estimated_speech_ms >= 246);
}

#[test]
fn matrix_case_0147() {
    let source = format!("Slide 147 content\n[pause:247]\n[cue:Advance 147]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 247 });
    assert!(parsed.estimated_speech_ms >= 247);
}

#[test]
fn matrix_case_0148() {
    let source = format!("Slide 148 content\n[pause:248]\n[cue:Advance 148]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 248 });
    assert!(parsed.estimated_speech_ms >= 248);
}

#[test]
fn matrix_case_0149() {
    let source = format!("Slide 149 content\n[pause:249]\n[cue:Advance 149]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 249 });
    assert!(parsed.estimated_speech_ms >= 249);
}

#[test]
fn matrix_case_0150() {
    let source = format!("Slide 150 content\n[pause:250]\n[cue:Advance 150]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 250 });
    assert!(parsed.estimated_speech_ms >= 250);
}

#[test]
fn matrix_case_0151() {
    let source = format!("Slide 151 content\n[pause:251]\n[cue:Advance 151]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 251 });
    assert!(parsed.estimated_speech_ms >= 251);
}

#[test]
fn matrix_case_0152() {
    let source = format!("Slide 152 content\n[pause:252]\n[cue:Advance 152]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 252 });
    assert!(parsed.estimated_speech_ms >= 252);
}

#[test]
fn matrix_case_0153() {
    let source = format!("Slide 153 content\n[pause:253]\n[cue:Advance 153]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 253 });
    assert!(parsed.estimated_speech_ms >= 253);
}

#[test]
fn matrix_case_0154() {
    let source = format!("Slide 154 content\n[pause:254]\n[cue:Advance 154]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 254 });
    assert!(parsed.estimated_speech_ms >= 254);
}

#[test]
fn matrix_case_0155() {
    let source = format!("Slide 155 content\n[pause:255]\n[cue:Advance 155]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 255 });
    assert!(parsed.estimated_speech_ms >= 255);
}

#[test]
fn matrix_case_0156() {
    let source = format!("Slide 156 content\n[pause:256]\n[cue:Advance 156]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 256 });
    assert!(parsed.estimated_speech_ms >= 256);
}

#[test]
fn matrix_case_0157() {
    let source = format!("Slide 157 content\n[pause:257]\n[cue:Advance 157]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 257 });
    assert!(parsed.estimated_speech_ms >= 257);
}

#[test]
fn matrix_case_0158() {
    let source = format!("Slide 158 content\n[pause:258]\n[cue:Advance 158]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 258 });
    assert!(parsed.estimated_speech_ms >= 258);
}

#[test]
fn matrix_case_0159() {
    let source = format!("Slide 159 content\n[pause:259]\n[cue:Advance 159]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 259 });
    assert!(parsed.estimated_speech_ms >= 259);
}

#[test]
fn matrix_case_0160() {
    let source = format!("Slide 160 content\n[pause:260]\n[cue:Advance 160]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 260 });
    assert!(parsed.estimated_speech_ms >= 260);
}

#[test]
fn matrix_case_0161() {
    let source = format!("Slide 161 content\n[pause:261]\n[cue:Advance 161]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 261 });
    assert!(parsed.estimated_speech_ms >= 261);
}

#[test]
fn matrix_case_0162() {
    let source = format!("Slide 162 content\n[pause:262]\n[cue:Advance 162]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 262 });
    assert!(parsed.estimated_speech_ms >= 262);
}

#[test]
fn matrix_case_0163() {
    let source = format!("Slide 163 content\n[pause:263]\n[cue:Advance 163]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 263 });
    assert!(parsed.estimated_speech_ms >= 263);
}

#[test]
fn matrix_case_0164() {
    let source = format!("Slide 164 content\n[pause:264]\n[cue:Advance 164]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 264 });
    assert!(parsed.estimated_speech_ms >= 264);
}

#[test]
fn matrix_case_0165() {
    let source = format!("Slide 165 content\n[pause:265]\n[cue:Advance 165]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 265 });
    assert!(parsed.estimated_speech_ms >= 265);
}

#[test]
fn matrix_case_0166() {
    let source = format!("Slide 166 content\n[pause:266]\n[cue:Advance 166]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 266 });
    assert!(parsed.estimated_speech_ms >= 266);
}

#[test]
fn matrix_case_0167() {
    let source = format!("Slide 167 content\n[pause:267]\n[cue:Advance 167]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 267 });
    assert!(parsed.estimated_speech_ms >= 267);
}

#[test]
fn matrix_case_0168() {
    let source = format!("Slide 168 content\n[pause:268]\n[cue:Advance 168]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 268 });
    assert!(parsed.estimated_speech_ms >= 268);
}

#[test]
fn matrix_case_0169() {
    let source = format!("Slide 169 content\n[pause:269]\n[cue:Advance 169]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 269 });
    assert!(parsed.estimated_speech_ms >= 269);
}

#[test]
fn matrix_case_0170() {
    let source = format!("Slide 170 content\n[pause:270]\n[cue:Advance 170]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 270 });
    assert!(parsed.estimated_speech_ms >= 270);
}

#[test]
fn matrix_case_0171() {
    let source = format!("Slide 171 content\n[pause:271]\n[cue:Advance 171]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 271 });
    assert!(parsed.estimated_speech_ms >= 271);
}

#[test]
fn matrix_case_0172() {
    let source = format!("Slide 172 content\n[pause:272]\n[cue:Advance 172]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 272 });
    assert!(parsed.estimated_speech_ms >= 272);
}

#[test]
fn matrix_case_0173() {
    let source = format!("Slide 173 content\n[pause:273]\n[cue:Advance 173]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 273 });
    assert!(parsed.estimated_speech_ms >= 273);
}

#[test]
fn matrix_case_0174() {
    let source = format!("Slide 174 content\n[pause:274]\n[cue:Advance 174]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 274 });
    assert!(parsed.estimated_speech_ms >= 274);
}

#[test]
fn matrix_case_0175() {
    let source = format!("Slide 175 content\n[pause:275]\n[cue:Advance 175]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 275 });
    assert!(parsed.estimated_speech_ms >= 275);
}

#[test]
fn matrix_case_0176() {
    let source = format!("Slide 176 content\n[pause:276]\n[cue:Advance 176]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 276 });
    assert!(parsed.estimated_speech_ms >= 276);
}

#[test]
fn matrix_case_0177() {
    let source = format!("Slide 177 content\n[pause:277]\n[cue:Advance 177]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 277 });
    assert!(parsed.estimated_speech_ms >= 277);
}

#[test]
fn matrix_case_0178() {
    let source = format!("Slide 178 content\n[pause:278]\n[cue:Advance 178]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 278 });
    assert!(parsed.estimated_speech_ms >= 278);
}

#[test]
fn matrix_case_0179() {
    let source = format!("Slide 179 content\n[pause:279]\n[cue:Advance 179]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 279 });
    assert!(parsed.estimated_speech_ms >= 279);
}

#[test]
fn matrix_case_0180() {
    let source = format!("Slide 180 content\n[pause:280]\n[cue:Advance 180]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 280 });
    assert!(parsed.estimated_speech_ms >= 280);
}

#[test]
fn matrix_case_0181() {
    let source = format!("Slide 181 content\n[pause:281]\n[cue:Advance 181]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 281 });
    assert!(parsed.estimated_speech_ms >= 281);
}

#[test]
fn matrix_case_0182() {
    let source = format!("Slide 182 content\n[pause:282]\n[cue:Advance 182]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 282 });
    assert!(parsed.estimated_speech_ms >= 282);
}

#[test]
fn matrix_case_0183() {
    let source = format!("Slide 183 content\n[pause:283]\n[cue:Advance 183]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 283 });
    assert!(parsed.estimated_speech_ms >= 283);
}

#[test]
fn matrix_case_0184() {
    let source = format!("Slide 184 content\n[pause:284]\n[cue:Advance 184]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 284 });
    assert!(parsed.estimated_speech_ms >= 284);
}

#[test]
fn matrix_case_0185() {
    let source = format!("Slide 185 content\n[pause:285]\n[cue:Advance 185]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 285 });
    assert!(parsed.estimated_speech_ms >= 285);
}

#[test]
fn matrix_case_0186() {
    let source = format!("Slide 186 content\n[pause:286]\n[cue:Advance 186]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 286 });
    assert!(parsed.estimated_speech_ms >= 286);
}

#[test]
fn matrix_case_0187() {
    let source = format!("Slide 187 content\n[pause:287]\n[cue:Advance 187]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 287 });
    assert!(parsed.estimated_speech_ms >= 287);
}

#[test]
fn matrix_case_0188() {
    let source = format!("Slide 188 content\n[pause:288]\n[cue:Advance 188]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 288 });
    assert!(parsed.estimated_speech_ms >= 288);
}

#[test]
fn matrix_case_0189() {
    let source = format!("Slide 189 content\n[pause:289]\n[cue:Advance 189]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 289 });
    assert!(parsed.estimated_speech_ms >= 289);
}

#[test]
fn matrix_case_0190() {
    let source = format!("Slide 190 content\n[pause:290]\n[cue:Advance 190]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 290 });
    assert!(parsed.estimated_speech_ms >= 290);
}

#[test]
fn matrix_case_0191() {
    let source = format!("Slide 191 content\n[pause:291]\n[cue:Advance 191]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 291 });
    assert!(parsed.estimated_speech_ms >= 291);
}

#[test]
fn matrix_case_0192() {
    let source = format!("Slide 192 content\n[pause:292]\n[cue:Advance 192]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 292 });
    assert!(parsed.estimated_speech_ms >= 292);
}

#[test]
fn matrix_case_0193() {
    let source = format!("Slide 193 content\n[pause:293]\n[cue:Advance 193]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 293 });
    assert!(parsed.estimated_speech_ms >= 293);
}

#[test]
fn matrix_case_0194() {
    let source = format!("Slide 194 content\n[pause:294]\n[cue:Advance 194]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 294 });
    assert!(parsed.estimated_speech_ms >= 294);
}

#[test]
fn matrix_case_0195() {
    let source = format!("Slide 195 content\n[pause:295]\n[cue:Advance 195]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 295 });
    assert!(parsed.estimated_speech_ms >= 295);
}

#[test]
fn matrix_case_0196() {
    let source = format!("Slide 196 content\n[pause:296]\n[cue:Advance 196]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 296 });
    assert!(parsed.estimated_speech_ms >= 296);
}

#[test]
fn matrix_case_0197() {
    let source = format!("Slide 197 content\n[pause:297]\n[cue:Advance 197]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 297 });
    assert!(parsed.estimated_speech_ms >= 297);
}

#[test]
fn matrix_case_0198() {
    let source = format!("Slide 198 content\n[pause:298]\n[cue:Advance 198]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 298 });
    assert!(parsed.estimated_speech_ms >= 298);
}

#[test]
fn matrix_case_0199() {
    let source = format!("Slide 199 content\n[pause:299]\n[cue:Advance 199]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 299 });
    assert!(parsed.estimated_speech_ms >= 299);
}

#[test]
fn matrix_case_0200() {
    let source = format!("Slide 200 content\n[pause:300]\n[cue:Advance 200]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 300 });
    assert!(parsed.estimated_speech_ms >= 300);
}

#[test]
fn matrix_case_0201() {
    let source = format!("Slide 201 content\n[pause:301]\n[cue:Advance 201]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 301 });
    assert!(parsed.estimated_speech_ms >= 301);
}

#[test]
fn matrix_case_0202() {
    let source = format!("Slide 202 content\n[pause:302]\n[cue:Advance 202]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 302 });
    assert!(parsed.estimated_speech_ms >= 302);
}

#[test]
fn matrix_case_0203() {
    let source = format!("Slide 203 content\n[pause:303]\n[cue:Advance 203]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 303 });
    assert!(parsed.estimated_speech_ms >= 303);
}

#[test]
fn matrix_case_0204() {
    let source = format!("Slide 204 content\n[pause:304]\n[cue:Advance 204]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 304 });
    assert!(parsed.estimated_speech_ms >= 304);
}

#[test]
fn matrix_case_0205() {
    let source = format!("Slide 205 content\n[pause:305]\n[cue:Advance 205]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 305 });
    assert!(parsed.estimated_speech_ms >= 305);
}

#[test]
fn matrix_case_0206() {
    let source = format!("Slide 206 content\n[pause:306]\n[cue:Advance 206]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 306 });
    assert!(parsed.estimated_speech_ms >= 306);
}

#[test]
fn matrix_case_0207() {
    let source = format!("Slide 207 content\n[pause:307]\n[cue:Advance 207]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 307 });
    assert!(parsed.estimated_speech_ms >= 307);
}

#[test]
fn matrix_case_0208() {
    let source = format!("Slide 208 content\n[pause:308]\n[cue:Advance 208]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 308 });
    assert!(parsed.estimated_speech_ms >= 308);
}

#[test]
fn matrix_case_0209() {
    let source = format!("Slide 209 content\n[pause:309]\n[cue:Advance 209]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 309 });
    assert!(parsed.estimated_speech_ms >= 309);
}

#[test]
fn matrix_case_0210() {
    let source = format!("Slide 210 content\n[pause:310]\n[cue:Advance 210]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 310 });
    assert!(parsed.estimated_speech_ms >= 310);
}

#[test]
fn matrix_case_0211() {
    let source = format!("Slide 211 content\n[pause:311]\n[cue:Advance 211]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 311 });
    assert!(parsed.estimated_speech_ms >= 311);
}

#[test]
fn matrix_case_0212() {
    let source = format!("Slide 212 content\n[pause:312]\n[cue:Advance 212]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 312 });
    assert!(parsed.estimated_speech_ms >= 312);
}

#[test]
fn matrix_case_0213() {
    let source = format!("Slide 213 content\n[pause:313]\n[cue:Advance 213]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 313 });
    assert!(parsed.estimated_speech_ms >= 313);
}

#[test]
fn matrix_case_0214() {
    let source = format!("Slide 214 content\n[pause:314]\n[cue:Advance 214]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 314 });
    assert!(parsed.estimated_speech_ms >= 314);
}

#[test]
fn matrix_case_0215() {
    let source = format!("Slide 215 content\n[pause:315]\n[cue:Advance 215]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 315 });
    assert!(parsed.estimated_speech_ms >= 315);
}

#[test]
fn matrix_case_0216() {
    let source = format!("Slide 216 content\n[pause:316]\n[cue:Advance 216]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 316 });
    assert!(parsed.estimated_speech_ms >= 316);
}

#[test]
fn matrix_case_0217() {
    let source = format!("Slide 217 content\n[pause:317]\n[cue:Advance 217]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 317 });
    assert!(parsed.estimated_speech_ms >= 317);
}

#[test]
fn matrix_case_0218() {
    let source = format!("Slide 218 content\n[pause:318]\n[cue:Advance 218]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 318 });
    assert!(parsed.estimated_speech_ms >= 318);
}

#[test]
fn matrix_case_0219() {
    let source = format!("Slide 219 content\n[pause:319]\n[cue:Advance 219]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 319 });
    assert!(parsed.estimated_speech_ms >= 319);
}

#[test]
fn matrix_case_0220() {
    let source = format!("Slide 220 content\n[pause:320]\n[cue:Advance 220]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 320 });
    assert!(parsed.estimated_speech_ms >= 320);
}

#[test]
fn matrix_case_0221() {
    let source = format!("Slide 221 content\n[pause:321]\n[cue:Advance 221]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 321 });
    assert!(parsed.estimated_speech_ms >= 321);
}

#[test]
fn matrix_case_0222() {
    let source = format!("Slide 222 content\n[pause:322]\n[cue:Advance 222]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 322 });
    assert!(parsed.estimated_speech_ms >= 322);
}

#[test]
fn matrix_case_0223() {
    let source = format!("Slide 223 content\n[pause:323]\n[cue:Advance 223]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 323 });
    assert!(parsed.estimated_speech_ms >= 323);
}

#[test]
fn matrix_case_0224() {
    let source = format!("Slide 224 content\n[pause:324]\n[cue:Advance 224]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 324 });
    assert!(parsed.estimated_speech_ms >= 324);
}

#[test]
fn matrix_case_0225() {
    let source = format!("Slide 225 content\n[pause:325]\n[cue:Advance 225]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 325 });
    assert!(parsed.estimated_speech_ms >= 325);
}

#[test]
fn matrix_case_0226() {
    let source = format!("Slide 226 content\n[pause:326]\n[cue:Advance 226]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 326 });
    assert!(parsed.estimated_speech_ms >= 326);
}

#[test]
fn matrix_case_0227() {
    let source = format!("Slide 227 content\n[pause:327]\n[cue:Advance 227]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 327 });
    assert!(parsed.estimated_speech_ms >= 327);
}

#[test]
fn matrix_case_0228() {
    let source = format!("Slide 228 content\n[pause:328]\n[cue:Advance 228]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 328 });
    assert!(parsed.estimated_speech_ms >= 328);
}

#[test]
fn matrix_case_0229() {
    let source = format!("Slide 229 content\n[pause:329]\n[cue:Advance 229]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 329 });
    assert!(parsed.estimated_speech_ms >= 329);
}

#[test]
fn matrix_case_0230() {
    let source = format!("Slide 230 content\n[pause:330]\n[cue:Advance 230]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 330 });
    assert!(parsed.estimated_speech_ms >= 330);
}

#[test]
fn matrix_case_0231() {
    let source = format!("Slide 231 content\n[pause:331]\n[cue:Advance 231]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 331 });
    assert!(parsed.estimated_speech_ms >= 331);
}

#[test]
fn matrix_case_0232() {
    let source = format!("Slide 232 content\n[pause:332]\n[cue:Advance 232]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 332 });
    assert!(parsed.estimated_speech_ms >= 332);
}

#[test]
fn matrix_case_0233() {
    let source = format!("Slide 233 content\n[pause:333]\n[cue:Advance 233]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 333 });
    assert!(parsed.estimated_speech_ms >= 333);
}

#[test]
fn matrix_case_0234() {
    let source = format!("Slide 234 content\n[pause:334]\n[cue:Advance 234]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 334 });
    assert!(parsed.estimated_speech_ms >= 334);
}

#[test]
fn matrix_case_0235() {
    let source = format!("Slide 235 content\n[pause:335]\n[cue:Advance 235]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 335 });
    assert!(parsed.estimated_speech_ms >= 335);
}

#[test]
fn matrix_case_0236() {
    let source = format!("Slide 236 content\n[pause:336]\n[cue:Advance 236]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 336 });
    assert!(parsed.estimated_speech_ms >= 336);
}

#[test]
fn matrix_case_0237() {
    let source = format!("Slide 237 content\n[pause:337]\n[cue:Advance 237]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 337 });
    assert!(parsed.estimated_speech_ms >= 337);
}

#[test]
fn matrix_case_0238() {
    let source = format!("Slide 238 content\n[pause:338]\n[cue:Advance 238]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 338 });
    assert!(parsed.estimated_speech_ms >= 338);
}

#[test]
fn matrix_case_0239() {
    let source = format!("Slide 239 content\n[pause:339]\n[cue:Advance 239]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 339 });
    assert!(parsed.estimated_speech_ms >= 339);
}

#[test]
fn matrix_case_0240() {
    let source = format!("Slide 240 content\n[pause:340]\n[cue:Advance 240]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 340 });
    assert!(parsed.estimated_speech_ms >= 340);
}

#[test]
fn matrix_case_0241() {
    let source = format!("Slide 241 content\n[pause:341]\n[cue:Advance 241]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 341 });
    assert!(parsed.estimated_speech_ms >= 341);
}

#[test]
fn matrix_case_0242() {
    let source = format!("Slide 242 content\n[pause:342]\n[cue:Advance 242]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 342 });
    assert!(parsed.estimated_speech_ms >= 342);
}

#[test]
fn matrix_case_0243() {
    let source = format!("Slide 243 content\n[pause:343]\n[cue:Advance 243]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 343 });
    assert!(parsed.estimated_speech_ms >= 343);
}

#[test]
fn matrix_case_0244() {
    let source = format!("Slide 244 content\n[pause:344]\n[cue:Advance 244]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 344 });
    assert!(parsed.estimated_speech_ms >= 344);
}

#[test]
fn matrix_case_0245() {
    let source = format!("Slide 245 content\n[pause:345]\n[cue:Advance 245]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 345 });
    assert!(parsed.estimated_speech_ms >= 345);
}

#[test]
fn matrix_case_0246() {
    let source = format!("Slide 246 content\n[pause:346]\n[cue:Advance 246]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 346 });
    assert!(parsed.estimated_speech_ms >= 346);
}

#[test]
fn matrix_case_0247() {
    let source = format!("Slide 247 content\n[pause:347]\n[cue:Advance 247]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 347 });
    assert!(parsed.estimated_speech_ms >= 347);
}

#[test]
fn matrix_case_0248() {
    let source = format!("Slide 248 content\n[pause:348]\n[cue:Advance 248]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 348 });
    assert!(parsed.estimated_speech_ms >= 348);
}

#[test]
fn matrix_case_0249() {
    let source = format!("Slide 249 content\n[pause:349]\n[cue:Advance 249]");
    let parsed = parse_notes(&source, NotesOptions::default()).unwrap();
    assert_eq!(parsed.word_count, 3);
    assert_eq!(parsed.blocks.len(), 3);
    assert_eq!(parsed.blocks[1], NoteBlock::Pause { milliseconds: 349 });
    assert!(parsed.estimated_speech_ms >= 349);
}

