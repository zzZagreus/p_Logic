pub mod m_Item{

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Letter { 
        A, a, B, b, C, c, D, d, E, e, F, f, G, g, H, h, I, i, J, j, K, k, L, l, M, m, N, n, O, o, P, p, Q, q, R, r, S, s, T, t, U, u, V, v, W, w, X, x, Y, y, Z, z 
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

pub mod m_Expression{
    use crate::m_Item::Item;
    use std::ops::{Index, IndexMut};
    use std::slice::SliceIndex;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Expression{
        ex_arr: Vec<Item>,
    }

    impl Expression{
        pub fn new() -> Expression{
            Expression{
                ex_arr: Vec::<Item>::new()
            }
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

    enum Part {
        part_Expr(Expression),
        part_Item(Item),
    }

    struct Parts{
        part_arr: Vec<Part>,
    }

}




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
