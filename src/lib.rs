pub mod m_Item{

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Letter { 
        A, a, B, b, C, c, D, d, E, e, F, f, G, g, H, h, I, i, J, j, K, k, L, l, M, m, N, n, O, o, P, p, Q, q, R, r, S, s, T, t, U, u, V, v, W, w, X, x, Y, y, Z, z 
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Prop{
        letter: Letter,
        subscript: Option<usize>
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Item{
        Atom(Prop),
        Neg,
        Arrow,
        LeftB,
        RightB,
    }

    impl Letter {
        pub fn from_char(c: char) -> Result<Letter, String> {
            match c {
                'A' => Ok(Letter::A),
                'a' => Ok(Letter::a),
                'B' => Ok(Letter::B),
                'b' => Ok(Letter::b),
                'C' => Ok(Letter::C),
                'c' => Ok(Letter::c),
                'D' => Ok(Letter::D),
                'd' => Ok(Letter::d),
                'E' => Ok(Letter::E),
                'e' => Ok(Letter::e),
                'F' => Ok(Letter::F),
                'f' => Ok(Letter::f),
                'G' => Ok(Letter::G),
                'g' => Ok(Letter::g),
                'H' => Ok(Letter::H),
                'h' => Ok(Letter::h),
                'I' => Ok(Letter::I),
                'i' => Ok(Letter::i),
                'J' => Ok(Letter::J),
                'j' => Ok(Letter::j),
                'K' => Ok(Letter::K),
                'k' => Ok(Letter::k),
                'L' => Ok(Letter::L),
                'l' => Ok(Letter::l),
                'M' => Ok(Letter::M),
                'm' => Ok(Letter::m),
                'N' => Ok(Letter::N),
                'n' => Ok(Letter::n),
                'O' => Ok(Letter::O),
                'o' => Ok(Letter::o),
                'P' => Ok(Letter::P),
                'p' => Ok(Letter::p),
                'Q' => Ok(Letter::Q),
                'q' => Ok(Letter::q),
                'R' => Ok(Letter::R),
                'r' => Ok(Letter::r),
                'S' => Ok(Letter::S),
                's' => Ok(Letter::s),
                'T' => Ok(Letter::T),
                't' => Ok(Letter::t),
                'U' => Ok(Letter::U),
                'u' => Ok(Letter::u),
                'V' => Ok(Letter::V),
                'v' => Ok(Letter::v),
                'W' => Ok(Letter::W),
                'w' => Ok(Letter::w),
                'X' => Ok(Letter::X),
                'x' => Ok(Letter::x),
                'Y' => Ok(Letter::Y),
                'y' => Ok(Letter::y),
                'Z' => Ok(Letter::Z),
                'z' => Ok(Letter::z),
                _ => Err(format!("Letter Err: Not a letter.")),
            }
        }
    }

    impl Prop{
        pub fn set(letter: &Letter, subscript: Option<usize>) -> Prop{
            Prop{
                letter: letter.clone(),
                subscript: subscript
            }
        }

        pub fn letter(&self) -> &Letter {
            &self.letter
        }

        pub fn subscript(&self) -> Option<usize> {
            self.subscript
        }
    }

    impl Item{

        pub fn new_Atom(p: &Prop) -> Item { Item::Atom(p.clone()) }
        pub fn new_Neg() -> Item { Item::Neg }
        pub fn new_Arrow() -> Item { Item::Arrow }
        pub fn new_LeftB() -> Item { Item::LeftB }
        pub fn new_RightB() -> Item { Item::RightB }

        pub fn is_Atom(&self) -> bool { matches!(self, Item::Atom(_)) }
        pub fn is_Neg(&self) -> bool { matches!(self, Item::Neg) }
        pub fn is_Arrow(&self) -> bool { matches!(self, Item::Arrow) }
        pub fn is_LeftB(&self) -> bool { matches!(self, Item::LeftB) }
        pub fn is_RightB(&self) -> bool { matches!(self, Item::RightB) }
    }
    
    
}

pub mod m_Formula{
    use crate::m_Item::{Item,Prop,Letter};
    use crate::m_Parts::{Part,Parts};
    use std::ops::{Deref,Index,IndexMut};
    use std::slice::SliceIndex;
    use rand::Rng;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Expression{
        ex_arr: Vec<Item>,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Formula{
        expr: Expression,
        tree: Parts,
    }

    impl Formula{
        pub fn to_Parts(&self) -> Parts{
            self.tree.clone()
        }
    }// Written by K3.1Pro

    impl Deref for Formula{
        type Target = Expression;

        fn deref(&self) -> &Self::Target{
            &self.expr
        }
    }// Written by K3.1Pro

    fn is_F(part: &Part) -> bool{
        matches!(
            part,
            Part::Part_as_Item(Item::Atom(_)) | Part::Part_as_Parts(_)
        )
    }// Written by K3.1Pro

    pub fn check_Layer(layer: &Parts) -> Result<(), String>{
        match layer.get(0..layer.len()){
            Some([Part::Part_as_Item(Item::Atom(_))]) => Ok(()),
            Some([Part::Part_as_Item(Item::Neg), f]) if is_F(f) => Ok(()),
            Some([left,Part::Part_as_Item(Item::Arrow),right])
                if is_F(left) && is_F(right) => Ok(()),
            _ => Err(String::from("Formula Err: invalid formula layer.")),
        }
    }// Written by K3.1Pro

    // #region support of Expression

    impl Expression{
        pub fn new() -> Expression{
            Expression{
                ex_arr: Vec::<Item>::new()
            }
        }

        pub fn rand_new(length: usize) -> Expression{
            let mut rng = rand::rng();
            let mut expr = Expression::new();

            for _ in 0..length{
                let item = match rng.random_range(0..5){
                    0 => {
                        let letter_index = rng.random_range(0u8..52u8);
                        let letter_char = if letter_index < 26{
                            (b'A' + letter_index) as char
                        }
                        else{
                            (b'a' + letter_index - 26) as char
                        };
                        let prop_Letter = Letter::from_char(letter_char)
                            .expect("Generated letter must be valid.");
                        let prop = Prop::set(&prop_Letter, None);
                        Item::new_Atom(&prop)
                    },
                    1 => Item::new_Neg(),
                    2 => Item::new_Arrow(),
                    3 => Item::new_LeftB(),
                    _ => Item::new_RightB(),
                };
                expr.push(&item);
            }

            expr
        }

        pub fn push(&mut self, item: &Item){
            self.ex_arr.push(item.clone());
        } 

        pub fn len(&self) -> usize{ 
            self.ex_arr.len()
        }

        pub fn is_empty(&self) -> bool {
            self.ex_arr.is_empty()
        }

        pub fn get<I>(&self, index: I) -> Option<&I::Output>
        where
            I: SliceIndex<[Item]>,
        {
            self.ex_arr.get(index)
        }

        pub fn as_slice(&self) -> &[Item] {
            self.ex_arr.as_slice()
        }

        pub fn display(&self) -> String {
            let mut result = String::new();

            for item in &self.ex_arr {
                match item {
                    Item::Atom(prop) => {
                        result.push_str(&format!("{:?}", prop.letter()));

                        if let Some(subscript) = prop.subscript() {
                            result.push_str(&format!("_{subscript}"));
                        }
                    }
                    Item::Neg => result.push('¬'),
                    Item::Arrow => result.push('→'),
                    Item::LeftB => result.push('('),
                    Item::RightB => result.push(')'),
                }
            }

            result
        }

        pub fn set(items: Vec<Item>) -> Expression {
            Expression {
                ex_arr: items,
            }
        }

        pub fn from_String(s: &String) -> Result<Expression, String>{
            
            // #region variables used
            let mut expr = Expression::new();
            let chars:Vec<char> = s.trim().chars().collect();
            let mut count = 0;
            // #endregion

            while count < chars.len(){
                if chars[count].is_ascii_alphabetic(){
                    let prop_Letter = Letter::from_char(chars[count])?;

                    match chars.get(count + 1){
                        Some('_') =>{
                            let mut subscript = String::new();
                            count +=1;

                            while chars.get(count+1) != None{
                                match chars[count+1].is_ascii_digit(){
                                    true =>{
                                        subscript.push(chars[count+1]);
                                        count +=1;
                                    }
                                    false =>{break}
                                }  
                            }
                            match subscript.is_empty(){
                                true => {return Err(format!("Wrong subscript at position '{}'.",count + 1));}
                                false => {
                                    let subscript: usize = subscript
                                        .parse::<usize>()
                                        .map_err(|_| String::from("Invalid subscript."))?;
                                    let prop = Prop::set(&prop_Letter, Some(subscript));
                                    expr.push(&Item::new_Atom(&prop));
                                }
                            }
                        },

                        None =>{
                            let prop = Prop::set(&prop_Letter, None);
                            expr.push(&Item::new_Atom(&prop));
                        },

                        Some(_) =>{
                            let prop = Prop::set(&prop_Letter, None);
                            expr.push(&Item::new_Atom(&prop));
                        }
                    }
                }
                else{
                    let Item_to_add = match chars[count]{
                        '¬' | '~' => Item::new_Neg(),
                        '→' => Item::new_Arrow(),
                        '(' => Item::new_LeftB(),
                        ')' => Item::new_RightB(),
                        _ => {
                            return Err(format!(
                                "Expression Err: unrecognized character '{}'.",
                                chars[count]
                            ));
                        }
                    };
                    expr.push(&Item_to_add);
                }
                count += 1;
            }
            Ok(expr)
        }

        pub fn check_Formula(&self) -> Result<Formula, String>{
            let mut stack = vec![Parts::new()];

            for item in self.as_slice(){
                match item{
                    Item::LeftB => stack.push(Parts::new()),
                    Item::RightB => {
                        if stack.len() == 1{
                            return Err(String::from("Formula Err: unmatched right bracket."));
                        }

                        // 弹出的层中，所有嵌套块都已在此前关闭并验证。
                        let layer = stack.pop().unwrap();
                        check_Layer(&layer)?;
                        stack.last_mut().unwrap().push(&Part::Part_as_Parts(layer));
                    },
                    Item::Atom(_) | Item::Neg | Item::Arrow => {
                        stack.last_mut().unwrap().push(&Part::Part_as_Item(*item));
                    },
                }
            }

            if stack.len() != 1{
                return Err(String::from("Formula Err: unmatched left bracket."));
            }

            let tree = stack.pop().unwrap();
            if tree.len() == 1{
                if let Some(Part::Part_as_Parts(root_layer)) = tree.get(0){
                    if root_layer.len() == 1
                        && matches!(
                            root_layer.get(0),
                            Some(Part::Part_as_Item(Item::Atom(_)))
                        )
                    {
                        return Err(String::from("Formula Err: bracketed atom is not a formula."));
                    }

                    return Ok(Formula{
                        expr: self.clone(),
                        tree,
                    });
                }
            }

            check_Layer(&tree)?;
            Ok(Formula{
                expr: self.clone(),
                tree,
            })
        }// Written by K3.1Pro

    }

    impl<I> Index<I> for Expression
    where
        I: SliceIndex<[Item]>,
    {
        type Output = I::Output;

        fn index(&self, index: I) -> &Self::Output {
            &self.ex_arr[index]
        }
    }

    impl<I> IndexMut<I> for Expression
    where
        I: SliceIndex<[Item]>,
    {
        fn index_mut(&mut self, index: I) -> &mut Self::Output {
            &mut self.ex_arr[index]
        }
    }
    // #endregion support of Expression
}

pub mod m_Parts{
    use crate::m_Item::Item;
    use std::ops::Index;
    use std::slice::SliceIndex;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Parts{
        part_arr: Vec<Part>,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Part{
        Part_as_Item(Item),
        Part_as_Parts(Parts),
    }

    impl Parts{
        pub fn new() -> Parts {
            Parts {
                part_arr: Vec::new(),
            }
        }

        pub fn len(&self) -> usize {
            self.part_arr.len()
        }

        pub fn get<I>(&self, index: I) -> Option<&I::Output>
        where
            I: SliceIndex<[Part]>,
        {
            self.part_arr.get(index)
        }

        pub fn push(&mut self, part: &Part) {
            self.part_arr.push(part.clone());
        }

        pub fn extend(&mut self, other: Parts) {
            self.part_arr.extend(other.part_arr);
        }

        pub fn zip(&self, start: usize, end: usize) -> Result<Parts, String> {
            if start > end || end > self.part_arr.len() {
                Err(format!("Zip Err: invalid range."))
            } else if end - start < 2 {
                Err(format!(
                    "Zip Err: select at least two parts to compress."
                ))
            } else {
                let mut result = Parts::new();
                for part in &self.part_arr[..start] {
                    result.push(part);
                }

                let mut zipped = Parts::new();
                for part in &self.part_arr[start..end] {
                    zipped.push(part);
                }
                result.push(&Part::Part_as_Parts(zipped));

                for part in &self.part_arr[end..] {
                    result.push(part);
                }

                Ok(result)
            }
        }// Written by K3.1Pro

        pub fn expand(&self) -> Parts {
            let mut flattened = Parts::new();

            for part in &self.part_arr {
                match part {
                    Part::Part_as_Item(_) => {
                        flattened.push(part);
                    }

                    Part::Part_as_Parts(Parts_found) => {
                        flattened.extend(Parts_found.expand());
                    }
                }
            }

            flattened
        }

        pub fn count_layer(&self) -> usize{
            let mut max_layer:usize = 0;
            let mut current_layer:usize = 0;

            for part in &self.part_arr{
                match part{
                    Part::Part_as_Item(_) =>{
                        current_layer = 1;
                    },
                    Part::Part_as_Parts(Parts_inside) =>{
                        current_layer += 1 + Parts_inside.count_layer();
                    }
                }

                if max_layer < current_layer{
                    max_layer = current_layer;
                }

                current_layer = 0;
            }

            max_layer

        }

        pub fn part_layers(&self) -> Vec<usize>{
            self.part_arr
                .iter()
                .map(|part| match part{
                    Part::Part_as_Item(_) => 1,
                    Part::Part_as_Parts(Parts_inside) => 1 + Parts_inside.count_layer(),
                })
                .collect()
        }// Written by K3.1Pro

        pub fn shallow_match(&self, P2: &Parts) -> Result<bool,String>{
            let P1 = self;

            Ok(P1.len()==P2.len()
                &&
                P1.part_arr.iter()
                .zip(P2.part_arr.iter())
                .all(|(P1_part,P2_part)| match(P1_part, P2_part){
                    ( Part::Part_as_Item(P1_Item),Part::Part_as_Item(P2_Item) ) =>{
                        match (P1_Item, P2_Item){
                            (Item::Atom(_),Item::Atom(_)) => true,
                            _ => P1_Item == P2_Item
                        }
                    }

                    ( Part::Part_as_Parts(_), Part::Part_as_Parts(_)) => true,
                    _ => false
                 }
                )
            )
        }

        pub fn deep_match(&self, other: &Parts) -> bool{
            self.len()==other.len()
                &&
                self.part_arr.iter()
                .zip(other.part_arr.iter())
                .all(|(part,other_part)| match(part,other_part){
                    (Part::Part_as_Item(item),Part::Part_as_Item(other_item)) =>{
                        match(item,other_item){
                            (Item::Atom(_),Item::Atom(_)) => true,
                            _ => item == other_item
                        }
                    }

                    (Part::Part_as_Parts(parts),Part::Part_as_Parts(other_parts)) =>{
                        parts.deep_match(other_parts)
                    },
                    _ => false
                })
        }// Written by K3.1Pro
    }

    impl<I> Index<I> for Parts
    where
        I: SliceIndex<[Part]>,
    {
        type Output = I::Output;

        fn index(&self, index: I) -> &Self::Output {
            &self.part_arr[index]
        }
    }
}

pub mod m_Proof{
    use crate::m_Item::{Item,Prop};
    use crate::m_Formula::{check_Layer,Expression};
    use crate::m_Parts::{Part,Parts};
    use std::collections::HashMap;
    use std::ops::Deref;

    pub type RuleLibrary = HashMap<String,(String,Parts)>;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Proof{
        parts: Parts,
        origins: Vec<Vec<Option<usize>>>,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Line(Parts);

    impl Deref for Proof{
        type Target = Parts;

        fn deref(&self) -> &Self::Target{
            &self.parts
        }
    }

    impl Deref for Line{
        type Target = Parts;

        fn deref(&self) -> &Self::Target{
            &self.0
        }
    }

    struct TextLine{
        body: String,
        citation: String,
    }

    pub fn premises(rule: &Parts) -> &Parts{
        match rule.get(0){
            Some(Part::Part_as_Parts(parts)) => parts,
            _ => panic!("Rule Err: checked rule must contain a premise box."),
        }
    }

    pub fn conclusion(rule: &Parts) -> &Parts{
        match rule.get(1){
            Some(Part::Part_as_Parts(parts)) => parts,
            _ => panic!("Rule Err: checked rule must contain a conclusion."),
        }
    }

    pub fn check_Rule(rule: &Parts) -> Result<(), String>{
        if rule.len() != 2{
            return Err(String::from("Rule Err: a rule must have exactly two members."));
        }

        let premise_Box = match rule.get(0){
            Some(Part::Part_as_Parts(parts)) => parts,
            _ => return Err(String::from("Rule Err: premise box must be Parts.")),
        };
        let rule_Conclusion = match rule.get(1){
            Some(Part::Part_as_Parts(parts)) => parts,
            _ => return Err(String::from("Rule Err: conclusion must be Parts.")),
        };

        check_Layer(rule_Conclusion)?;
        for premise in premise_Box.get(0..premise_Box.len()).unwrap(){
            let premise = match premise{
                Part::Part_as_Parts(parts) => parts,
                _ => return Err(String::from("Rule Err: every premise must be Parts.")),
            };

            if check_Layer(premise).is_err(){
                check_Rule(premise)?;
            }
        }

        Ok(())
    }

    fn split_Top_Level(text: &str, delimiter: char) -> Result<Vec<String>, String>{
        let mut result = Vec::new();
        let mut depth = 0usize;
        let mut start = 0usize;

        for (index, ch) in text.char_indices(){
            match ch{
                '(' => depth += 1,
                ')' => {
                    if depth == 0{
                        return Err(String::from("Text Err: unmatched right bracket."));
                    }
                    depth -= 1;
                },
                _ if ch == delimiter && depth == 0 => {
                    result.push(text[start..index].trim().to_string());
                    start = index + ch.len_utf8();
                },
                _ => {},
            }
        }

        if depth != 0{
            return Err(String::from("Text Err: unmatched left bracket."));
        }

        result.push(text[start..].trim().to_string());
        Ok(result)
    }

    fn outer_Parentheses(text: &str) -> Option<&str>{
        let text = text.trim();
        if !text.starts_with('(') || !text.ends_with(')'){
            return None;
        }

        let mut depth = 0usize;
        for (index, ch) in text.char_indices(){
            match ch{
                '(' => depth += 1,
                ')' => {
                    depth = depth.checked_sub(1)?;
                    if depth == 0{
                        return if index + 1 == text.len(){
                            Some(&text[1..text.len() - 1])
                        }
                        else{
                            None
                        };
                    }
                },
                _ => {},
            }
        }
        None
    }

    fn parse_Formula_Tree(text: &str) -> Result<Parts, String>{
        let expr = Expression::from_String(&text.trim().to_string())?;
        Ok(expr.check_Formula()?.to_Parts())
    }

    fn parse_Rule(text: &str) -> Result<Parts, String>{
        let sides = split_Top_Level(text, '⊢')?;
        if sides.len() != 2 || sides[1].is_empty(){
            return Err(String::from("Rule Err: expected premises ⊢ conclusion."));
        }

        let mut premise_Box = Parts::new();
        if !sides[0].is_empty(){
            for premise_Text in split_Top_Level(&sides[0], ',')?{
                if premise_Text.is_empty(){
                    return Err(String::from("Rule Err: empty premise."));
                }

                let premise = if let Some(inner) = outer_Parentheses(&premise_Text){
                    if split_Top_Level(inner, '⊢')?.len() == 2{
                        parse_Rule(inner)?
                    }
                    else{
                        parse_Formula_Tree(&premise_Text)?
                    }
                }
                else{
                    parse_Formula_Tree(&premise_Text)?
                };
                premise_Box.push(&Part::Part_as_Parts(premise));
            }
        }

        let rule_Conclusion = parse_Formula_Tree(&sides[1])?;
        let mut rule = Parts::new();
        rule.push(&Part::Part_as_Parts(premise_Box));
        rule.push(&Part::Part_as_Parts(rule_Conclusion));
        Ok(rule)
    }

    pub fn parse_Rule_Library(text: &str) -> Result<RuleLibrary, String>{
        let mut entries = Vec::new();
        let mut current_Id: Option<String> = None;
        let mut current_Text = String::new();

        let flush = |id: &mut Option<String>,
                     content: &mut String,
                     entries: &mut Vec<(String,String)>| -> Result<(), String>{
            if let Some(id) = id.take(){
                if content.trim().is_empty(){
                    return Err(format!("Rule library Err: entry [{id}] has no rule."));
                }
                entries.push((id,content.trim().to_string()));
            }
            content.clear();
            Ok(())
        };

        for raw_Line in text.lines(){
            let line = raw_Line.trim();
            if line.starts_with('[') && line.ends_with(']'){
                flush(&mut current_Id,&mut current_Text,&mut entries)?;
                let id = &line[1..line.len() - 1];
                if id.is_empty(){
                    return Err(String::from("Rule library Err: empty entry id."));
                }
                current_Id = Some(id.to_string());
            }
            else if line.is_empty(){
                flush(&mut current_Id,&mut current_Text,&mut entries)?;
            }
            else{
                if current_Id.is_none(){
                    return Err(String::from("Rule library Err: rule appears before an entry id."));
                }
                if !current_Text.is_empty(){
                    current_Text.push(' ');
                }
                current_Text.push_str(line);
            }
        }
        flush(&mut current_Id,&mut current_Text,&mut entries)?;

        let mut library = RuleLibrary::new();
        for (id,text) in entries{
            let rule = parse_Rule(&text)
                .map_err(|error| format!("Rule library entry [{id}]: {error}"))?;
            check_Rule(&rule)
                .map_err(|error| format!("Rule library entry [{id}]: {error}"))?;
            if library.insert(id.clone(),(text,rule)).is_some(){
                return Err(format!("Rule library Err: duplicate entry [{id}]."));
            }
        }
        Ok(library)
    }

    fn bind_check(pattern: &Parts, target: &Parts, table: &mut HashMap<Prop,Parts>) -> bool{
        if pattern.len() != target.len(){
            return false;
        }

        pattern.get(0..pattern.len()).unwrap().iter()
            .zip(target.get(0..target.len()).unwrap().iter())
            .all(|(pattern_Part,target_Part)| match (pattern_Part,target_Part){
                (Part::Part_as_Item(Item::Atom(prop)),_) => {
                    let target_Tree = match target_Part{
                        Part::Part_as_Item(Item::Atom(_)) => {
                            let mut tree = Parts::new();
                            tree.push(target_Part);
                            tree
                        },
                        Part::Part_as_Parts(parts) => parts.clone(),
                        _ => return false,
                    };

                    if let Some(bound) = table.get(prop){
                        bound == &target_Tree
                    }
                    else{
                        table.insert(*prop,target_Tree);
                        true
                    }
                },
                (Part::Part_as_Item(pattern_Item),Part::Part_as_Item(target_Item)) => {
                    pattern_Item == target_Item
                },
                (Part::Part_as_Parts(pattern_Inside),Part::Part_as_Parts(target_Inside)) => {
                    bind_check(pattern_Inside,target_Inside,table)
                },
                _ => false,
            })
    }

    pub fn substitute(pattern: &Parts, table: &HashMap<Prop,Parts>) -> Result<Parts, String>{
        if pattern.len() == 1{
            if let Some(Part::Part_as_Item(Item::Atom(prop))) = pattern.get(0){
                return table.get(prop).cloned().ok_or_else(||
                    format!("Substitute Err: unbound variable {prop:?}."));
            }
        }

        let mut result = Parts::new();
        for part in pattern.get(0..pattern.len()).unwrap(){
            match part{
                Part::Part_as_Item(Item::Atom(prop)) => {
                    let bound = table.get(prop).ok_or_else(||
                        format!("Substitute Err: unbound variable {prop:?}."))?;
                    if bound.len() == 1{
                        if let Some(item @ Part::Part_as_Item(_)) = bound.get(0){
                            result.push(item);
                            continue;
                        }
                    }
                    result.push(&Part::Part_as_Parts(bound.clone()));
                },
                Part::Part_as_Item(_) => result.push(part),
                Part::Part_as_Parts(inside) => {
                    result.push(&Part::Part_as_Parts(substitute(inside,table)?));
                },
            }
        }
        Ok(result)
    }

    impl Line{
        pub fn from_String(body: &str, citation: &str) -> Result<Line, String>{
            let body_Tree = parse_Formula_Tree(body)?;
            let mut citation_Box = Parts::new();

            if !citation.trim().is_empty(){
                let mut entries = split_Top_Level(citation,',')?;
                let rule_Text = entries.pop().unwrap();
                if rule_Text.is_empty(){
                    return Err(String::from("Line Err: missing terminal rule."));
                }

                let mut premise_Sequence = Parts::new();
                for premise in entries{
                    if premise.is_empty(){
                        return Err(String::from("Line Err: empty cited premise."));
                    }
                    premise_Sequence.push(&Part::Part_as_Parts(parse_Formula_Tree(&premise)?));
                }

                let rule_Text = outer_Parentheses(&rule_Text).unwrap_or(&rule_Text);
                let rule = parse_Rule(rule_Text)?;
                check_Rule(&rule)?;
                citation_Box.push(&Part::Part_as_Parts(premise_Sequence));
                citation_Box.push(&Part::Part_as_Parts(rule));
            }

            let mut line = Parts::new();
            line.push(&Part::Part_as_Parts(body_Tree));
            line.push(&Part::Part_as_Parts(citation_Box));
            Ok(Line(line))
        }
    }

    impl Proof{
        pub fn from_String(text: &str, library: &RuleLibrary) -> Result<Proof, String>{
            let mut text_Lines = Vec::new();
            for raw_Line in text.lines(){
                if raw_Line.trim().is_empty(){
                    continue;
                }
                let (body,citation) = raw_Line.split_once('|')
                    .map(|(body,citation)| (body.trim(),citation.trim()))
                    .unwrap_or((raw_Line.trim(),""));
                if body.is_empty(){
                    return Err(format!("Proof line {}: empty body.",text_Lines.len() + 1));
                }
                text_Lines.push(TextLine{
                    body: body.to_string(),
                    citation: citation.to_string(),
                });
            }

            let mut bodies: Vec<String> = Vec::new();
            let mut resolved_Lines = Vec::new();
            let mut origins = Vec::new();
            for (index,line) in text_Lines.into_iter().enumerate(){
                let line_Number = index + 1;
                let mut resolved = Vec::new();
                let mut line_Origins = Vec::new();
                if !line.citation.is_empty(){
                    for reference in split_Top_Level(&line.citation,',')?{
                        if reference.is_empty(){
                            return Err(format!("Proof line {line_Number}: empty reference."));
                        }
                        if let Ok(number) = reference.parse::<usize>(){
                            if number == 0 || number >= line_Number || number > bodies.len(){
                                return Err(format!("Proof line {line_Number}: invalid line reference {number}."));
                            }
                            resolved.push(bodies[number - 1].clone());
                            line_Origins.push(Some(number));
                        }
                        else if let Some((text,_)) = library.get(&reference){
                            resolved.push(format!("({text})"));
                        }
                        else{
                            return Err(format!("Proof line {line_Number}: unknown rule [{reference}]."));
                        }
                    }
                }

                bodies.push(line.body.clone());
                resolved_Lines.push(TextLine{
                    body: line.body,
                    citation: resolved.join(","),
                });
                origins.push(line_Origins);
            }

            let mut proof = Parts::new();
            for (index,line) in resolved_Lines.into_iter().enumerate(){
                let line = Line::from_String(&line.body,&line.citation)
                    .map_err(|error| format!("Proof line {}: {error}",index + 1))?;
                proof.push(&Part::Part_as_Parts(line.0));
            }
            Ok(Proof{parts: proof, origins})
        }
    }

    pub fn check_Line(line: &Line) -> Result<(), String>{
        if line.0.len() != 2{
            return Err(String::from("Line Err: a line must contain body and citation."));
        }
        let body = match line.0.get(0){
            Some(Part::Part_as_Parts(parts)) => parts,
            _ => return Err(String::from("Line Err: body must be Parts.")),
        };
        let citation = match line.0.get(1){
            Some(Part::Part_as_Parts(parts)) => parts,
            _ => return Err(String::from("Line Err: citation must be Parts.")),
        };
        if citation.len() == 0{
            return Ok(());
        }
        if citation.len() != 2{
            return Err(String::from("Line Err: malformed citation."));
        }

        let targets = match citation.get(0){
            Some(Part::Part_as_Parts(parts)) => parts,
            _ => return Err(String::from("Line Err: premise sequence must be Parts.")),
        };
        let rule = match citation.get(1){
            Some(Part::Part_as_Parts(parts)) => parts,
            _ => return Err(String::from("Line Err: terminal rule must be Parts.")),
        };
        check_Rule(rule)?;

        let rule_Premises = premises(rule);
        if targets.len() != rule_Premises.len(){
            return Err(String::from("Line Err: premise count mismatch."));
        }

        let mut table = HashMap::new();
        if rule_Premises.len() == 0{
            if !bind_check(conclusion(rule),body,&mut table){
                return Err(String::from("Line Err: axiom conclusion does not match body."));
            }
        }
        else{
            for (pattern,target) in rule_Premises.get(0..rule_Premises.len()).unwrap().iter()
                .zip(targets.get(0..targets.len()).unwrap().iter())
            {
                let pattern = match pattern{
                    Part::Part_as_Parts(parts) => parts,
                    _ => return Err(String::from("Line Err: invalid rule premise.")),
                };
                let target = match target{
                    Part::Part_as_Parts(parts) => parts,
                    _ => return Err(String::from("Line Err: invalid cited premise.")),
                };
                if check_Layer(pattern).is_err(){
                    return Err(String::from("Line Err: subrule application is not supported yet."));
                }
                if !bind_check(pattern,target,&mut table){
                    return Err(String::from("Line Err: premise binding failed."));
                }
            }
        }

        if !bind_check(conclusion(rule),body,&mut table){
            return Err(String::from("Line Err: conclusion pattern does not match body."));
        }
        let expected = substitute(conclusion(rule),&table)?;
        if &expected != body{
            return Err(String::from("Line Err: substituted conclusion differs from body."));
        }
        Ok(())
    }

    struct Proof_Context<'a>{
        lines: &'a Parts,
        origins: &'a [Vec<Option<usize>>],
    }

    fn context_Line(context: &Proof_Context, index: usize) -> Result<Line, String>{
        match context.lines.get(index){
            Some(Part::Part_as_Parts(parts)) => Ok(Line(parts.clone())),
            _ => Err(format!("Subproof Err: invalid proof line {}.",index + 1)),
        }
    }

    fn derivation_Details(line: &Line) -> Result<(&Parts,&Parts,&Parts), String>{
        if line.0.len() != 2{
            return Err(String::from("Subproof Err: malformed line."));
        }
        let body = match line.0.get(0){
            Some(Part::Part_as_Parts(parts)) => parts,
            _ => return Err(String::from("Subproof Err: body must be Parts.")),
        };
        let citation = match line.0.get(1){
            Some(Part::Part_as_Parts(parts)) => parts,
            _ => return Err(String::from("Subproof Err: citation must be Parts.")),
        };
        if citation.len() == 0{
            return Err(String::from("Subproof Err: cannot expand a premise line."));
        }
        if citation.len() != 2{
            return Err(String::from("Subproof Err: malformed citation."));
        }
        let targets = match citation.get(0){
            Some(Part::Part_as_Parts(parts)) => parts,
            _ => return Err(String::from("Subproof Err: premise sequence must be Parts.")),
        };
        let rule = match citation.get(1){
            Some(Part::Part_as_Parts(parts)) => parts,
            _ => return Err(String::from("Subproof Err: terminal rule must be Parts.")),
        };
        check_Rule(rule)?;
        Ok((body,targets,rule))
    }

    fn conclusion_Matches(
        pattern: &Parts,
        expected: &Parts,
        table: &HashMap<Prop,Parts>,
    ) -> bool{
        substitute(pattern,table)
            .map(|actual| &actual == expected)
            .unwrap_or(false)
    }

    fn normalize_Assumptions(
        pattern: &Parts,
        segment: Parts,
        table: &mut HashMap<Prop,Parts>,
        conclusion_Pattern: &Parts,
        expected: &Parts,
    ) -> Result<Parts, String>{
        let pattern_Premises = premises(pattern);
        if pattern_Premises.len() != 1{
            let mut trial = table.clone();
            if bind_check(pattern,&segment,&mut trial)
                && conclusion_Matches(conclusion_Pattern,expected,&trial)
            {
                *table = trial;
                return Ok(segment);
            }
            return Err(String::from("Subproof Err: segment does not match the subrule."));
        }

        let segment_Premises = premises(&segment);
        for candidate in segment_Premises.get(0..segment_Premises.len()).unwrap(){
            let mut assumptions = Parts::new();
            assumptions.push(candidate);
            let mut normalized = Parts::new();
            normalized.push(&Part::Part_as_Parts(assumptions));
            normalized.push(&Part::Part_as_Parts(conclusion(&segment).clone()));

            let mut trial = table.clone();
            if bind_check(pattern,&normalized,&mut trial)
                && conclusion_Matches(conclusion_Pattern,expected,&trial)
            {
                *table = trial;
                return Ok(normalized);
            }
        }
        Err(String::from("Subproof Err: no hypothesis candidate matches."))
    }

    fn normalize_Derivation(
        pattern: &Parts,
        line_Index: usize,
        context: &Proof_Context,
        table: &mut HashMap<Prop,Parts>,
        conclusion_Pattern: &Parts,
        expected: &Parts,
    ) -> Result<Parts, String>{
        check_At(context,line_Index)
            .map_err(|error| format!("Subproof Err: invalid segment: {error}"))?;
        let line = context_Line(context,line_Index)?;
        let (body,targets,rule) = derivation_Details(&line)?;
        let line_Premises = premises(rule);
        if targets.len() != line_Premises.len(){
            return Err(String::from("Subproof Err: premise count mismatch in segment."));
        }

        let mut working = table.clone();
        let mut direct_Premises = Parts::new();
        for (index,pattern_Part) in line_Premises.get(0..line_Premises.len()).unwrap().iter().enumerate(){
            let nested_Pattern = match pattern_Part{
                Part::Part_as_Parts(parts) => parts,
                _ => return Err(String::from("Subproof Err: invalid nested premise.")),
            };
            if check_Layer(nested_Pattern).is_ok(){
                direct_Premises.push(&targets[index]);
            }
            else{
                let origin = context.origins.get(line_Index)
                    .and_then(|origins| origins.get(index))
                    .and_then(|origin| *origin)
                    .ok_or_else(|| String::from("Subproof Err: missing line provenance."))?;
                let nested = normalize_Derivation(
                    nested_Pattern,
                    origin - 1,
                    context,
                    &mut working,
                    conclusion_Pattern,
                    expected,
                )?;
                direct_Premises.push(&Part::Part_as_Parts(nested));
            }
        }

        let mut segment = Parts::new();
        segment.push(&Part::Part_as_Parts(direct_Premises));
        segment.push(&Part::Part_as_Parts(body.clone()));
        let normalized = normalize_Assumptions(
            pattern,
            segment,
            &mut working,
            conclusion_Pattern,
            expected,
        )?;
        *table = working;
        Ok(normalized)
    }

    fn check_Subproof_Line(
        line: &Line,
        line_Index: usize,
        context: &Proof_Context,
    ) -> Result<(), String>{
        let (body,targets,rule) = derivation_Details(line)?;
        let rule_Premises = premises(rule);
        if targets.len() != rule_Premises.len(){
            return Err(String::from("Line Err: premise count mismatch."));
        }

        let mut table = HashMap::new();
        for (index,pattern_Part) in rule_Premises.get(0..rule_Premises.len()).unwrap().iter().enumerate(){
            let pattern = match pattern_Part{
                Part::Part_as_Parts(parts) => parts,
                _ => return Err(String::from("Line Err: invalid rule premise.")),
            };
            let target = match &targets[index]{
                Part::Part_as_Parts(parts) => parts,
                _ => return Err(String::from("Line Err: invalid cited premise.")),
            };
            if check_Layer(pattern).is_ok(){
                if !bind_check(pattern,target,&mut table){
                    return Err(String::from("Line Err: premise binding failed."));
                }
            }
            else{
                let origin = context.origins.get(line_Index)
                    .and_then(|origins| origins.get(index))
                    .and_then(|origin| *origin)
                    .ok_or_else(|| String::from("Subproof Err: missing line provenance."))?;
                normalize_Derivation(
                    pattern,
                    origin - 1,
                    context,
                    &mut table,
                    conclusion(rule),
                    body,
                )?;
            }
        }

        if !bind_check(conclusion(rule),body,&mut table){
            return Err(String::from("Line Err: conclusion pattern does not match body."));
        }
        let expected = substitute(conclusion(rule),&table)?;
        if &expected != body{
            return Err(String::from("Line Err: substituted conclusion differs from body."));
        }
        Ok(())
    }

    fn check_At(context: &Proof_Context, index: usize) -> Result<(), String>{
        let line = context_Line(context,index)?;
        match check_Line(&line){
            Ok(()) => Ok(()),
            Err(error) if error.contains("subrule application") => {
                check_Subproof_Line(&line,index,context)
                    .map_err(|subproof_Error| format!("Proof line {}: {subproof_Error}",index + 1))
            },
            Err(error) => Err(format!("Proof line {}: {error}",index + 1)),
        }
    }

    pub fn check_Proof(proof: &Proof) -> Result<(), String>{
        let context = Proof_Context{
            lines: &proof.parts,
            origins: &proof.origins,
        };
        for index in 0..proof.parts.len(){
            check_At(&context,index)?;
        }
        Ok(())
    }
}// Written by K3.1Pro




/*
    impl Expression{
        fn rand_Expression(length:usize) -> Expression;
        fn check_Formula(&self) -> Result<Formula, String>{
            
            let mut part_arrary = Parts::form_expr(self);
            let mut count = 0;
            let mut count_layer = 0;

            let mut scan = Vec::new();

            'process_Brace: loop{
                if count < self.len() {
                    match self[count]{
                        Item::LeftB => {

                            part_arrary.push(Part::new());
                        }

                        Item::RightB => {
                            // find the closest left brace's position closestLeftB
                            if part_arrary.check_gramma(closestLeftB,count){
                                part_arrary.to_Formula(closestLeftB,count);
                            }
                            else {break}

                            part_arrary.zip(closestLeftB,count);
                        }
                        
                        _ => {scan.push(0)}
                    }

                }

                else{break}
                
            }


                    
        }

        fn display();
        
        fn to_Polish() -> {
            //
        }
    }
    impl Formula{
        fn dispaly();
    }
}
*/


/*
后续模块暂时整体保留为注释，避免未完成代码影响 Item 模块的编译和测试。

pub mod m_Proof{
    
    struct cite;

    struct ProofLine{
        line: Formula,
        refer: cite
    }

    struct Proof{
        Vec<ProofLine>;
    }

    enum Pattern{
        Var(char),
        Atom(Prop),
        Neg(Box<Pattern>),
        Imply(Box<Pattern>,Box<Pattern>)
    }

    mod m_Proof_open{
        fn checkProof{
            // 逐行读取，存储数据
            // 每行分离expression和引用。
            // expression.check_Formula。检查引用格式
            // 根据引用的最后一项，填充前面若干项的内容，形成Tree，比对该
        }
    }

}

pub mod m_Read_String{

    fn read_word(word: &char)-> Item{

        if word.is_ascii_alphabetic(){
            Item
        }

        else{
            match word{
            '¬'|'~' =>{Ok(Item::Neg)},
            '→' =>{Ok(Item::Arrow)},
            '(' =>{LeftB},
            ')' =>{RightB}
            }
        }

    }
}
    
    fn read_Line(line: &String) -> Expression{
        
        // Define temporay variables
        let mut chars = line.trim().chars().collect();

        let mut temp_number = String::new();
        let mut subs:usize = -1;

        let mut count = 0;

        while count < chars.len(){
            if chars[count].is_ascii_alphabetic(){
                
                let sym = Letter::from_char(chars[count]); 

                count += 1;
                if chars[count] == '_'{
                    let count += 1;
                    let another_count = count;
                    while chars[count].is_digit(){
                        count += 1;
                    }

                    let slice = chars[another_count, cnout];
                    if slice.len() == 0 {break Item::Atom((sym,None))}
                    else{
                        let number:usize = slice
                            .parse::<usize>()
                            .expect("erro in reaLine function in readString mod");
                        break Item::Atom((sym, subs));
                    }
            }
            else{
                count += 1;

                match chars[count]{
                '¬'|'~' =>{expr.push(Item::Neg)},
                '→' =>{expr.push(Item::Arrow)},
                '(' =>{expr.push(Item::LeftB)},
                ')' =>{expr.push(RightB)}
                _ => {expr.push(NotItem)}
                }

                
            }
        }
    }

    fn read_Proof(Text: String) -> Proof;

    enum error{
        NotItem(char)
    }
}

fn main(){

    // Test
}
*/

#[cfg(target_arch = "wasm32")]
mod wasm_Api{
    use crate::m_Proof::{check_Proof,parse_Rule_Library,Proof,RuleLibrary};
    use std::sync::{Mutex,OnceLock};
    use wasm_bindgen::prelude::*;

    static LIBRARY: OnceLock<Mutex<Option<RuleLibrary>>> = OnceLock::new();

    fn library() -> &'static Mutex<Option<RuleLibrary>>{
        LIBRARY.get_or_init(|| Mutex::new(None))
    }

    #[wasm_bindgen]
    pub fn load_library(txt: &str) -> String{
        match parse_Rule_Library(txt){
            Ok(loaded) => {
                let count = loaded.len();
                match library().lock(){
                    Ok(mut library) => {
                        *library = Some(loaded);
                        count.to_string()
                    },
                    Err(_) => String::from("规则库状态锁定失败。"),
                }
            },
            Err(error) => error,
        }
    }

    #[wasm_bindgen]
    pub fn check_proof(text: &str) -> String{
        let library = match library().lock(){
            Ok(library) => library,
            Err(_) => return String::from("规则库状态锁定失败。"),
        };
        let library = match library.as_ref(){
            Some(library) => library,
            None => return String::from("规则库尚未加载。"),
        };

        match Proof::from_String(text,library){
            Ok(proof) => match check_Proof(&proof){
                Ok(()) => String::from("证明成立"),
                Err(error) => error,
            },
            Err(error) => error,
        }
    }
}// Written by K3.1Pro
