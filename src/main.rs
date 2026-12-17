use p_Logic::m_Item::{Item, Prop, Letter};
use p_Logic::m_Expression::Expression;

fn main() -> Result<(), String> {
    
    // #region Test of Letter
    let mut a_letter = Letter::from_char('l')?;
    println!("Test: Letter lowercase: {a_letter:?}");

    let mut a_letter = Letter::from_char('L')?;
    println!("Test: Letter uppercase: {a_letter:?}");

    // let mut wrong_letter = Letter::from_char('1')?;
    // println!("Test: Letter invalid input: {wrong_letter:?}");
    // #endregion

    // #region Test of Prop
    let p1 = Prop::set(&a_letter, Some(1));
    let p = Prop::set(&a_letter, None);

    println!("Test: Prop with subscript: {p1:?}");
    println!("Test: Prop with no subscript: {p:?}");

    println!("Test: Prop.letter(){:?}", p1.letter());
    println!("Test: Prop.subs{:?}", p1.subscript());

    // #endregion

    // #region Test of Item constructors
    let atom = Item::new_Atom(&p);
    println!("Test: Item.new_Atom(): {atom:?}");

    let neg = Item::new_Neg();
    println!("Test: Item.new_Neg(): {neg:?}");

    let arrow = Item::new_Arrow();
    println!("Test: Item.new_Arrow(): {arrow:?}");

    let left_b = Item::new_LeftB();
    println!("Test: Item.new_LeftB(): {left_b:?}");

    let right_b = Item::new_RightB();
    println!("Test: Item.new_RightB(): {right_b:?}");
    // #endregion

    // #region Test of Item type checks
    println!("Test: Item.is_Atom() on Atom: {}", atom.is_Atom());
    println!("Test: Item.is_Atom() on Neg: {}", neg.is_Atom());

    println!("Test: Item.is_Neg() on Neg: {}", neg.is_Neg());
    println!("Test: Item.is_Neg() on Atom: {}", atom.is_Neg());

    println!("Test: Item.is_Arrow() on Arrow: {}", arrow.is_Arrow());
    println!("Test: Item.is_Arrow() on Neg: {}", neg.is_Arrow());

    println!("Test: Item.is_LeftB() on LeftB: {}", left_b.is_LeftB());
    println!("Test: Item.is_LeftB() on RightB: {}", right_b.is_LeftB());

    println!("Test: Item.is_RightB() on RightB: {}", right_b.is_RightB());
    println!("Test: Item.is_RightB() on LeftB: {}", left_b.is_RightB());
    
    let test_Letter = Letter::from_char('A')?;
    let test_Prop = Prop::set(&test_Letter, Some(0));
    let test_Item = Item::new_Atom(&test_Prop);

    println!("Test: Letter → Prop → Item::Atom: {:?}", test_Item);
    println!("Test: Item.is_Atom() after assembly: {}", test_Item.is_Atom());
    // #endregion

    // #region Test of Expression
    let mut new_Expr = Expression::new();
    println!("Test: Expression::new(): {new_Expr:?}");
    println!("Test: Expression::len(): {}", new_Expr.len());
    println!("Test: Expression.is_empty(): {}", new_Expr.is_empty());

    new_Expr.push(&atom);
    println!("Test: Expression.is_empty(): {}, {:?}", new_Expr.is_empty(), atom);

    new_Expr.push(&neg);
    new_Expr.push(&arrow);
    new_Expr.push(&left_b);
    new_Expr.push(&right_b);

    println!("Test: Expression::len(): {}", new_Expr.len());
    println!(
        "Test: Expression.push() with Atom, Neg, Arrow and brackets: {new_Expr:?}"
    );
    println!("Test: Expression::display():{}", new_Expr.display());

    let A = Item::Atom(Prop::set(&Letter::from_char('A')?, None));
    let B = Item::Atom(Prop::set(&Letter::from_char('B')?, None));
    let mut new_WFF = Expression::set(vec![A, Item::Arrow, B]);
    println!("new_WFF:{:?}", new_WFF.display());
    
    let first = &new_WFF[0].clone();
    println!("Test: new_WFF[0]:{:?}", first);
    new_WFF[0] = neg;
    println!("Test: change new_WFF:{:?}", new_WFF.display());

    new_WFF[0..3].copy_from_slice(&[B, Item::Arrow, A]);
    println!("Test: reshaped new_WFF:{:?}", new_WFF.display());

    println!("Test:new_WFF[1..1].is_empty():{}", new_WFF[1..1].is_empty());
    // let try_err_oversizeE = new_WFF[1..4];

    println!("Test: new_WFF.get(0):{:?}", new_WFF.get(0));
    println!("Test: new_WFF.get(0..3):{:?}", new_WFF.get(0..3));
    println!("Test: new_WFF.get(1..1):{:?}", new_WFF.get(1..1));
    println!("Test: new_WFF.get(0..4):{:?}", new_WFF.get(0..4));
    // #endregion
    
    Ok(())
}