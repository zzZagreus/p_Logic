use p_Logic::m_Item::{Item, Prop, Letter};
use p_Logic::m_Formula::{check_Layer, Expression};
use p_Logic::m_Parts::{Part, Parts};
use p_Logic::m_Proof::{
    check_Proof, check_Rule, conclusion, parse_Rule_Library, premises, substitute, Proof,
};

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
    
    // #region Test of Expression.from_String
    let test_String = String::from("A→B");
    let parsed_Expr = Expression::from_String(&test_String)?;
    println!(
        "Test: Expression::from_String().display(): {}",
        parsed_Expr.display()
    );

    let complex_String = String::from("(¬p_0)→Q_12");
    let complex_Expr = Expression::from_String(&complex_String)?;
    println!(
        "Test: Expression::from_String() with subscripts: {}",
        complex_Expr.display()
    );

    let neg_String = String::from("~A");
    let neg_Expr = Expression::from_String(&neg_String)?;
    println!(
        "Test: Expression::from_String() with '~': {}",
        neg_Expr.display()
    );

    //let wrong_Char = Expression::from_String(&String::from("A$B"));
    //println!("Test: Expression::from_String() invalid character: {wrong_Char:?}");

    //let wrong_Subscript = Expression::from_String(&String::from("A_"));
    //println!("Test: Expression::from_String() invalid subscript: {wrong_Subscript:?}");
    // #endregion

    // #region Test of Parts
    let mut new_Parts = Parts::new();
    println!("Test: Parts::new(): {new_Parts:?}");

    let atom_Part = Part::Part_as_Item(atom);
    new_Parts.push(&atom_Part);
    println!("Test: Parts::push() with Part_as_Item: {new_Parts:?}");

    let mut other_Parts = Parts::new();
    other_Parts.push(&Part::Part_as_Item(A));
    new_Parts.extend(other_Parts);
    println!("Test: Parts::extend(): {new_Parts:?}");

    let mut inner_Parts = Parts::new();
    inner_Parts.push(&Part::Part_as_Item(neg));
    inner_Parts.push(&Part::Part_as_Item(arrow));
    inner_Parts.push(&Part::Part_as_Item(B));

    let mut nested_Parts = Parts::new();
    nested_Parts.push(&Part::Part_as_Item(left_b));
    nested_Parts.push(&Part::Part_as_Parts(inner_Parts));
    nested_Parts.push(&Part::Part_as_Item(right_b));

    new_Parts.push(&Part::Part_as_Parts(nested_Parts));
    println!("Test: Parts nested structure: {new_Parts:?}");

    let expanded_Parts = new_Parts.expand();
    println!("Test: Parts::expand(): {expanded_Parts:?}");

    let mut expected_Parts = Parts::new();
    expected_Parts.push(&Part::Part_as_Item(atom));
    expected_Parts.push(&Part::Part_as_Item(A));
    expected_Parts.push(&Part::Part_as_Item(left_b));
    expected_Parts.push(&Part::Part_as_Item(neg));
    expected_Parts.push(&Part::Part_as_Item(arrow));
    expected_Parts.push(&Part::Part_as_Item(B));
    expected_Parts.push(&Part::Part_as_Item(right_b));

    assert_eq!(expanded_Parts, expected_Parts);
    println!("Test: Parts::expand() recursive order: passed");

    let empty_Parts = Parts::new();
    let empty_Layer = empty_Parts.count_layer();
    println!("Test: Parts::count_layer() on empty Parts: {empty_Layer}");
    assert_eq!(empty_Layer, 0);

    let parts_Layer = new_Parts.count_layer();
    println!("Test: Parts::count_layer() on nested Parts: {parts_Layer}");
    assert_eq!(parts_Layer, 3);
    println!("Test: Parts::count_layer() maximum depth: passed");

    let empty_Len = empty_Parts.len();
    println!("Test: Parts::len() on empty Parts: {empty_Len}");
    assert_eq!(empty_Len, 0);

    let outer_Len = new_Parts.len();
    println!("Test: Parts::len() on nested Parts: {outer_Len}");
    assert_eq!(outer_Len, 3);
    assert_eq!(expanded_Parts.len(), 7);
    println!("Test: Parts::len() outermost count: passed");

    let mut zip_Source = Parts::new();
    zip_Source.push(&Part::Part_as_Item(atom));
    zip_Source.push(&Part::Part_as_Item(A));
    zip_Source.push(&Part::Part_as_Item(neg));
    zip_Source.push(&Part::Part_as_Item(arrow));
    zip_Source.push(&Part::Part_as_Item(B));
    let zip_Source_Before = zip_Source.clone();

    let zipped_Parts = zip_Source.zip(1, 4)?;
    println!("Test: Parts::zip(1, 4): {zipped_Parts:?}");

    let mut expected_Zip_Inner = Parts::new();
    expected_Zip_Inner.push(&Part::Part_as_Item(A));
    expected_Zip_Inner.push(&Part::Part_as_Item(neg));
    expected_Zip_Inner.push(&Part::Part_as_Item(arrow));

    let mut expected_Zipped = Parts::new();
    expected_Zipped.push(&Part::Part_as_Item(atom));
    expected_Zipped.push(&Part::Part_as_Parts(expected_Zip_Inner));
    expected_Zipped.push(&Part::Part_as_Item(B));

    assert_eq!(zipped_Parts, expected_Zipped);
    assert_eq!(zipped_Parts.len(), 3);
    assert_eq!(zipped_Parts.expand(), zip_Source.expand());
    assert_eq!(zip_Source, zip_Source_Before);
    println!("Test: Parts::zip() structure, order and source immutability: passed");

    assert!(zip_Source.zip(0, 0).is_err());
    println!("Test: Parts::zip() rejects an empty range: passed");

    assert!(zip_Source.zip(0, 1).is_err());
    println!("Test: Parts::zip() rejects a single part: passed");

    assert!(zip_Source.zip(3, 1).is_err());
    println!("Test: Parts::zip() rejects start > end: passed");

    assert!(zip_Source.zip(0, 6).is_err());
    println!("Test: Parts::zip() rejects an out-of-bound range: passed");

    assert_eq!(zip_Source, zip_Source_Before);
    println!("Test: Parts::zip() failures preserve the source: passed");

    let read_Parts = zip_Source.clone();
    let read_Parts_Before = read_Parts.clone();

    println!("Test: Parts::get(0): {:?}", read_Parts.get(0));
    assert_eq!(read_Parts.get(0), Some(&Part::Part_as_Item(atom)));
    assert_eq!(read_Parts.get(2), Some(&Part::Part_as_Item(neg)));
    assert_eq!(read_Parts.get(4), Some(&Part::Part_as_Item(B)));

    let expected_Read_Range = [
        Part::Part_as_Item(A),
        Part::Part_as_Item(neg),
        Part::Part_as_Item(arrow),
    ];
    assert_eq!(
        read_Parts.get(1..4),
        Some(expected_Read_Range.as_slice())
    );

    let expected_Single_Read = [Part::Part_as_Item(neg)];
    assert_eq!(
        read_Parts.get(2..3),
        Some(expected_Single_Read.as_slice())
    );

    let empty_Read_Slice = read_Parts.get(2..2).unwrap();
    assert!(empty_Read_Slice.is_empty());
    assert!(read_Parts.get(5).is_none());
    assert!(read_Parts.get(3..1).is_none());
    assert!(read_Parts.get(3..6).is_none());

    assert_eq!(&read_Parts[0], &Part::Part_as_Item(atom));
    assert_eq!(&read_Parts[1..4], expected_Read_Range.as_slice());
    println!("Test: Parts::get() and Index valid ranges: passed");
    println!("Test: Parts::get() invalid ranges return None: passed");

    let nested_Read_Before = new_Parts.clone();
    let nested_Get = new_Parts.get(2).unwrap();
    println!("Test: Parts::get() nested member: {nested_Get:?}");
    assert!(matches!(nested_Get, Part::Part_as_Parts(_)));
    assert!(matches!(&new_Parts[2], Part::Part_as_Parts(_)));
    assert_eq!(nested_Get, &new_Parts[2]);
    assert_eq!(new_Parts, nested_Read_Before);

    assert!(empty_Parts.get(0).is_none());
    assert!(empty_Parts.get(0..0).unwrap().is_empty());
    assert_eq!(read_Parts, read_Parts_Before);
    println!("Test: Parts reads preserve nesting and source: passed");

    let empty_Layers = empty_Parts.part_layers();
    println!("Test: Parts::part_layers() on empty Parts: {empty_Layers:?}");
    assert_eq!(empty_Layers, vec![]);

    let mut single_Leaf_Parts = Parts::new();
    single_Leaf_Parts.push(&Part::Part_as_Item(atom));
    let single_Leaf_Layers = single_Leaf_Parts.part_layers();
    println!("Test: Parts::part_layers() on one leaf: {single_Leaf_Layers:?}");
    assert_eq!(single_Leaf_Layers, vec![1]);

    let mut flat_Layer_Parts = Parts::new();
    flat_Layer_Parts.push(&Part::Part_as_Item(atom));
    flat_Layer_Parts.push(&Part::Part_as_Item(A));
    flat_Layer_Parts.push(&Part::Part_as_Item(B));
    let flat_Layers = flat_Layer_Parts.part_layers();
    println!("Test: Parts::part_layers() on flat Parts: {flat_Layers:?}");
    assert_eq!(flat_Layers, vec![1, 1, 1]);

    let mut two_Level_Inner = Parts::new();
    two_Level_Inner.push(&Part::Part_as_Item(A));
    two_Level_Inner.push(&Part::Part_as_Item(B));

    let mut two_Level_Parts = Parts::new();
    two_Level_Parts.push(&Part::Part_as_Item(atom));
    two_Level_Parts.push(&Part::Part_as_Parts(two_Level_Inner));
    let two_Level_Layers = two_Level_Parts.part_layers();
    println!("Test: Parts::part_layers() on two levels: {two_Level_Layers:?}");
    assert_eq!(two_Level_Layers, vec![1, 2]);

    let mut deep_Inner = Parts::new();
    deep_Inner.push(&Part::Part_as_Item(B));

    let mut middle_Inner = Parts::new();
    middle_Inner.push(&Part::Part_as_Item(A));
    middle_Inner.push(&Part::Part_as_Parts(deep_Inner));

    let mut unbalanced_Parts = Parts::new();
    unbalanced_Parts.push(&Part::Part_as_Item(atom));
    unbalanced_Parts.push(&Part::Part_as_Parts(middle_Inner));
    unbalanced_Parts.push(&Part::Part_as_Item(neg));

    let unbalanced_Before = unbalanced_Parts.clone();
    let unbalanced_Layers = unbalanced_Parts.part_layers();
    println!("Test: Parts::part_layers() on unbalanced Parts: {unbalanced_Layers:?}");
    assert_eq!(unbalanced_Layers, vec![1, 3, 1]);
    assert_eq!(unbalanced_Parts, unbalanced_Before);
    println!("Test: Parts::part_layers() order and immutability: passed");
    // #endregion

    // #region Test of Parts.shallow_match
    let mut atom_Pattern = Parts::new();
    atom_Pattern.push(&Part::Part_as_Item(A));
    atom_Pattern.push(&Part::Part_as_Item(B));
    atom_Pattern.push(&Part::Part_as_Item(neg));
    atom_Pattern.push(&Part::Part_as_Item(arrow));
    atom_Pattern.push(&Part::Part_as_Item(A));

    let atom_Match = zip_Source.shallow_match(&atom_Pattern)?;
    println!("Test: Parts::shallow_match() atom matching: {atom_Match}");
    assert!(atom_Match);

    let mut operator_Mismatch = Parts::new();
    operator_Mismatch.push(&Part::Part_as_Item(A));
    operator_Mismatch.push(&Part::Part_as_Item(B));
    operator_Mismatch.push(&Part::Part_as_Item(left_b));
    operator_Mismatch.push(&Part::Part_as_Item(arrow));
    operator_Mismatch.push(&Part::Part_as_Item(A));
    assert!(!zip_Source.shallow_match(&operator_Mismatch)?);
    println!("Test: Parts::shallow_match() rejects different operators: passed");

    let mut short_Pattern = Parts::new();
    short_Pattern.push(&Part::Part_as_Item(A));
    short_Pattern.push(&Part::Part_as_Item(B));
    assert!(!zip_Source.shallow_match(&short_Pattern)?);
    println!("Test: Parts::shallow_match() rejects different lengths: passed");

    let mut nested_Pattern = Parts::new();
    nested_Pattern.push(&Part::Part_as_Item(A));
    nested_Pattern.push(&Part::Part_as_Item(B));
    nested_Pattern.push(&Part::Part_as_Parts(Parts::new()));
    assert!(new_Parts.shallow_match(&nested_Pattern)?);
    println!("Test: Parts::shallow_match() matches nested members by variant: passed");

    let mut leaf_Mismatch = Parts::new();
    leaf_Mismatch.push(&Part::Part_as_Item(A));
    leaf_Mismatch.push(&Part::Part_as_Item(B));
    leaf_Mismatch.push(&Part::Part_as_Item(neg));
    assert!(!new_Parts.shallow_match(&leaf_Mismatch)?);
    println!("Test: Parts::shallow_match() rejects leaf/nested mismatch: passed");

    assert!(empty_Parts.shallow_match(&Parts::new())?);
    assert_eq!(zip_Source, zip_Source_Before);
    assert_eq!(new_Parts, nested_Read_Before);
    println!("Test: Parts::shallow_match() empty and read-only behavior: passed");
    // #endregion

    // #region Test of Parts.deep_match
    let C = Item::Atom(Prop::set(&Letter::from_char('C')?, None));
    let D = Item::Atom(Prop::set(&Letter::from_char('D')?, None));

    let identical_Deep = new_Parts.clone();
    assert!(new_Parts.deep_match(&identical_Deep));
    println!("Test: Parts::deep_match() identical nested structure: passed");

    let mut deep_Atom_Inner = Parts::new();
    deep_Atom_Inner.push(&Part::Part_as_Item(neg));
    deep_Atom_Inner.push(&Part::Part_as_Item(arrow));
    deep_Atom_Inner.push(&Part::Part_as_Item(A));

    let mut deep_Atom_Nested = Parts::new();
    deep_Atom_Nested.push(&Part::Part_as_Item(left_b));
    deep_Atom_Nested.push(&Part::Part_as_Parts(deep_Atom_Inner));
    deep_Atom_Nested.push(&Part::Part_as_Item(right_b));

    let mut deep_Atom_Parts = Parts::new();
    deep_Atom_Parts.push(&Part::Part_as_Item(A));
    deep_Atom_Parts.push(&Part::Part_as_Item(B));
    deep_Atom_Parts.push(&Part::Part_as_Parts(deep_Atom_Nested));
    assert!(new_Parts.deep_match(&deep_Atom_Parts));
    println!("Test: Parts::deep_match() nested atom matching: passed");

    let mut left_Branch_Inner = Parts::new();
    left_Branch_Inner.push(&Part::Part_as_Item(A));
    left_Branch_Inner.push(&Part::Part_as_Item(arrow));
    left_Branch_Inner.push(&Part::Part_as_Item(B));

    let mut left_Branch = Parts::new();
    left_Branch.push(&Part::Part_as_Parts(left_Branch_Inner));
    left_Branch.push(&Part::Part_as_Item(arrow));
    left_Branch.push(&Part::Part_as_Item(A));

    let mut right_Branch_Inner = Parts::new();
    right_Branch_Inner.push(&Part::Part_as_Item(B));
    right_Branch_Inner.push(&Part::Part_as_Item(arrow));
    right_Branch_Inner.push(&Part::Part_as_Item(A));

    let mut right_Branch = Parts::new();
    right_Branch.push(&Part::Part_as_Item(A));
    right_Branch.push(&Part::Part_as_Item(arrow));
    right_Branch.push(&Part::Part_as_Parts(right_Branch_Inner));

    assert!(!left_Branch.deep_match(&right_Branch));
    println!("Test: Parts::deep_match() rejects different branch positions: passed");

    let mut left_BC = Parts::new();
    left_BC.push(&Part::Part_as_Item(B));
    left_BC.push(&Part::Part_as_Item(C));

    let mut left_Second_Level = Parts::new();
    left_Second_Level.push(&Part::Part_as_Item(A));
    left_Second_Level.push(&Part::Part_as_Parts(left_BC));

    let mut left_Second_Level_Tree = Parts::new();
    left_Second_Level_Tree.push(&Part::Part_as_Parts(left_Second_Level));
    left_Second_Level_Tree.push(&Part::Part_as_Item(D));

    let mut right_AB = Parts::new();
    right_AB.push(&Part::Part_as_Item(A));
    right_AB.push(&Part::Part_as_Item(B));

    let mut right_Second_Level = Parts::new();
    right_Second_Level.push(&Part::Part_as_Parts(right_AB));
    right_Second_Level.push(&Part::Part_as_Item(C));

    let mut right_Second_Level_Tree = Parts::new();
    right_Second_Level_Tree.push(&Part::Part_as_Parts(right_Second_Level));
    right_Second_Level_Tree.push(&Part::Part_as_Item(D));

    assert!(!left_Second_Level_Tree.deep_match(&right_Second_Level_Tree));
    println!("Test: Parts::deep_match() rejects different second-level structure: passed");

    let mut deep_Symbol_Inner = Parts::new();
    deep_Symbol_Inner.push(&Part::Part_as_Item(neg));
    deep_Symbol_Inner.push(&Part::Part_as_Item(neg));
    deep_Symbol_Inner.push(&Part::Part_as_Item(B));

    let mut deep_Symbol_Nested = Parts::new();
    deep_Symbol_Nested.push(&Part::Part_as_Item(left_b));
    deep_Symbol_Nested.push(&Part::Part_as_Parts(deep_Symbol_Inner));
    deep_Symbol_Nested.push(&Part::Part_as_Item(right_b));

    let mut deep_Symbol_Parts = Parts::new();
    deep_Symbol_Parts.push(&Part::Part_as_Item(A));
    deep_Symbol_Parts.push(&Part::Part_as_Item(B));
    deep_Symbol_Parts.push(&Part::Part_as_Parts(deep_Symbol_Nested));

    assert!(!new_Parts.deep_match(&deep_Symbol_Parts));
    println!("Test: Parts::deep_match() rejects nested symbol mismatch: passed");

    assert!(empty_Parts.deep_match(&Parts::new()));
    assert!(!empty_Parts.deep_match(&single_Leaf_Parts));
    assert_eq!(new_Parts, nested_Read_Before);
    println!("Test: Parts::deep_match() empty and non-empty behavior: passed");
    // #endregion

    // #region Test of Formula
    let valid_Formulas = ["p", "¬p", "p→q", "((p→q)→r)", "¬(p→q)"];
    for input in valid_Formulas{
        let expr = Expression::from_String(&input.to_string())?;
        let formula = expr.check_Formula()?;
        println!("Test: check_Formula({input:?}): Ok({})", formula.display());
        assert_eq!(formula.display(), input.to_string());
        assert_eq!(formula.as_slice(), expr.as_slice());
    }

    let deref_Expr = Expression::from_String(&String::from("p→q"))?;
    let deref_Formula = deref_Expr.check_Formula()?;
    assert_eq!(deref_Formula.len(), 3);
    assert!(!deref_Formula.is_empty());
    assert_eq!(deref_Formula.get(1), Some(&Item::Arrow));
    assert_eq!(deref_Formula.as_slice().len(), 3);
    assert_eq!(deref_Formula.display(), "p→q");
    assert_eq!(&deref_Formula[1], &Item::Arrow);
    assert!(deref_Formula.check_Formula().is_ok());
    println!("Test: Formula Deref read-only Expression operations: passed");

    let mut cloned_Tree = deref_Formula.to_Parts();
    let original_Tree_Len = cloned_Tree.len();
    cloned_Tree.push(&Part::Part_as_Item(A));
    assert_eq!(deref_Formula.to_Parts().len(), original_Tree_Len);
    assert_ne!(cloned_Tree, deref_Formula.to_Parts());
    println!("Test: Formula::to_Parts() returns an independent clone: passed");

    let invalid_Formulas = ["", "(¬p", "¬p)", "C(¬p)", "(p)", "()"];
    for input in invalid_Formulas{
        let expr = Expression::from_String(&input.to_string())?;
        let result = expr.check_Formula();
        println!("Test: check_Formula({input:?}).is_err(): {}", result.is_err());
        assert!(result.is_err());
    }

    let spaced_Input = Expression::from_String(&String::from("A B"));
    println!("Test: from_String(\"A B\").is_err(): {}", spaced_Input.is_err());
    assert!(spaced_Input.is_err());

    let adjacent_Atoms = Expression::set(vec![A, B]);
    let adjacent_Result = adjacent_Atoms.check_Formula();
    println!("Test: check_Formula(AB).is_err(): {}", adjacent_Result.is_err());
    assert!(adjacent_Result.is_err());

    let atom_Layer_Result = check_Layer(&single_Leaf_Parts);
    println!("Test: check_Layer([Atom]): {atom_Layer_Result:?}");
    assert!(atom_Layer_Result.is_ok());

    let mut neg_Layer = Parts::new();
    neg_Layer.push(&Part::Part_as_Item(neg));
    neg_Layer.push(&Part::Part_as_Parts(single_Leaf_Parts.clone()));
    let neg_Layer_Result = check_Layer(&neg_Layer);
    println!("Test: check_Layer([Neg, F]): {neg_Layer_Result:?}");
    assert!(neg_Layer_Result.is_ok());

    let mut implication_Layer = Parts::new();
    implication_Layer.push(&Part::Part_as_Item(A));
    implication_Layer.push(&Part::Part_as_Item(arrow));
    implication_Layer.push(&Part::Part_as_Parts(single_Leaf_Parts.clone()));
    let implication_Layer_Result = check_Layer(&implication_Layer);
    println!("Test: check_Layer([F, Arrow, F]): {implication_Layer_Result:?}");
    assert!(implication_Layer_Result.is_ok());

    let mut wrapped_Layer = Parts::new();
    wrapped_Layer.push(&Part::Part_as_Parts(single_Leaf_Parts.clone()));
    assert!(check_Layer(&wrapped_Layer).is_err());
    assert!(check_Layer(&empty_Parts).is_err());
    println!("Test: check_Layer rejects [Parts] and empty layers: passed");
    // Written by K3.1Pro
    // #endregion

    // #region Test of Proof
    let rule_Library_Text = "[MP]\nA, A→B ⊢ B\n\n[Ax1]\n⊢ A→(B→A)\n\n[→I]\n(A ⊢ B) ⊢ A→B";
    let rule_Library = parse_Rule_Library(rule_Library_Text)?;
    assert_eq!(rule_Library.len(), 3);

    let mp_Rule = &rule_Library.get("MP").unwrap().1;
    check_Rule(mp_Rule)?;
    assert_eq!(premises(mp_Rule).len(), 2);
    assert_eq!(conclusion(mp_Rule).len(), 1);

    let ax1_Rule = &rule_Library.get("Ax1").unwrap().1;
    check_Rule(ax1_Rule)?;
    assert_eq!(premises(ax1_Rule).len(), 0);

    let imply_Intro_Rule = &rule_Library.get("→I").unwrap().1;
    check_Rule(imply_Intro_Rule)?;
    let subrule = match premises(imply_Intro_Rule).get(0){
        Some(Part::Part_as_Parts(parts)) => parts,
        _ => panic!("→I premise should be a subrule"),
    };
    check_Rule(subrule)?;
    println!("Test: Proof rule library parses MP, Ax1 and recursive subrules: passed");

    let a_Prop = Prop::set(&Letter::from_char('A')?, None);
    let b_Prop = Prop::set(&Letter::from_char('B')?, None);
    let a_Tree = Expression::from_String(&String::from("r"))?.check_Formula()?.to_Parts();
    let b_Tree = Expression::from_String(&String::from("p→q"))?.check_Formula()?.to_Parts();
    let mut bindings = std::collections::HashMap::new();
    bindings.insert(a_Prop,a_Tree);
    bindings.insert(b_Prop,b_Tree.clone());

    assert_eq!(substitute(conclusion(mp_Rule),&bindings)?,b_Tree);
    let implication_Pattern = Expression::from_String(&String::from("A→B"))?
        .check_Formula()?.to_Parts();
    let expected_Substitution = Expression::from_String(&String::from("r→(p→q)"))?
        .check_Formula()?.to_Parts();
    assert_eq!(substitute(&implication_Pattern,&bindings)?,expected_Substitution);
    assert!(substitute(
        conclusion(mp_Rule),
        &std::collections::HashMap::new()
    ).is_err());
    println!("Test: substitute root, nested wrapping and unbound variable checks: passed");

    let valid_MP_Proof = Proof::from_String(
        "p\np→q\nq | 1,2,MP",
        &rule_Library
    )?;
    assert_eq!(valid_MP_Proof.len(),3);
    check_Proof(&valid_MP_Proof)?;
    println!("Test: check_Proof accepts p; p→q; q|1,2,MP: passed");

    let valid_Axiom_Proof = Proof::from_String(
        "p→(q→p) | Ax1",
        &rule_Library
    )?;
    check_Proof(&valid_Axiom_Proof)?;
    println!("Test: check_Proof accepts p→(q→p)|Ax1 with axiom binding: passed");

    let binding_Failure_Proof = Proof::from_String(
        "p\nr→q\nq | 1,2,MP",
        &rule_Library
    )?;
    let binding_Error = check_Proof(&binding_Failure_Proof).unwrap_err();
    println!("Test: shared binding failure: {binding_Error}");
    assert!(binding_Error.contains("binding"));

    let conclusion_Failure_Proof = Proof::from_String(
        "p\np→q\nr | 1,2,MP",
        &rule_Library
    )?;
    let conclusion_Error = check_Proof(&conclusion_Failure_Proof).unwrap_err();
    println!("Test: conclusion mismatch: {conclusion_Error}");
    assert!(conclusion_Error.contains("conclusion"));

    assert!(Proof::from_String("p\nq | Missing",&rule_Library).is_err());
    assert!(Proof::from_String("q | 1,MP",&rule_Library).is_err());
    assert!(Proof::from_String("p→",&rule_Library).is_err());
    println!("Test: Proof rejects unknown rules, forward references and invalid formulas: passed");

    let subproof_Library = parse_Rule_Library(
        &format!("{rule_Library_Text}\n\n[Id]\nA ⊢ A")
    )?;
    let valid_Subproof = Proof::from_String(
        "p\np | 1,Id\np→p | 2,→I",
        &subproof_Library
    )?;
    check_Proof(&valid_Subproof)?;
    println!("Test: check_Proof closes a real →I subproof: passed");

    let gamma_Library = parse_Rule_Library(
        &format!("{rule_Library_Text}\n\n[Id2]\nC, A ⊢ A")
    )?;
    let gamma_Subproof = Proof::from_String(
        "C\nA\nA | 1,2,Id2\nA→A | 3,→I",
        &gamma_Library
    )?;
    check_Proof(&gamma_Subproof)?;
    println!("Test: subproof normalization strips Γ and tries hypothesis candidates: passed");

    let invalid_Subproof = Proof::from_String(
        "p\np→(q→p) | 1,→I",
        &rule_Library
    )?;
    let subrule_Error = check_Proof(&invalid_Subproof).unwrap_err();
    println!("Test: subproof cannot expand a premise line: {subrule_Error}");
    assert!(subrule_Error.contains("Subproof Err"));

    let section11_Library = parse_Rule_Library(include_str!("../frontend/public/assets/rules.txt"))?;
    assert_eq!(section11_Library.len(),24);
    for (id,(_,rule)) in &section11_Library{
        check_Rule(rule).map_err(|error| format!("§11 rule [{id}]: {error}"))?;
    }
    println!("Test: §11 rules.txt parses and checks all 24 entries: passed");

    let formula_Rule_Proofs = [
        ("MP","p\np→q\nq | 2,1,MP"),
        ("后件律","p\nq→p | 1,后件律"),
        ("否前律","¬p\np→q | 1,否前律"),
        ("双否消","¬(¬p)\np | 1,双否消"),
        ("双否引","p\n¬(¬p) | 1,双否引"),
        ("传递","p→q\nq→r\np→r | 1,2,传递"),
        ("分配","p→(q→r)\np→q\np→r | 1,2,分配"),
        ("换位","p→q\n(¬q)→(¬p) | 1,换位"),
        ("Ax1","p→(q→p) | Ax1"),
        ("Ax2","(p→(q→r))→((p→q)→(p→r)) | Ax2"),
        ("Ax3","((¬p)→(¬q))→(q→p) | Ax3"),
        ("定理 11.2[1]","p\n¬p\nq | 1,2,定理 11.2[1]"),
        ("定理 11.2[3]","p\n(¬p)→q | 1,定理 11.2[3]"),
        ("定理 11.3[1]","p→q\n¬q\n¬p | 1,2,定理 11.3[1]"),
        ("定理 11.3[2]","p→(¬q)\nq\n¬p | 1,2,定理 11.3[2]"),
        ("定理 11.3[3]","(¬p)→q\n¬q\np | 1,2,定理 11.3[3]"),
        ("定理 11.3[4]","(¬p)→(¬q)\nq\np | 1,2,定理 11.3[4]"),
        ("定理 11.4[1]","(¬p)→p\np | 1,定理 11.4[1]"),
        ("定理 11.4[2]","p→q\np→(¬q)\n¬p | 1,2,定理 11.4[2]"),
        ("定理 11.4[3]","¬(p→q)\np | 1,定理 11.4[3]"),
        ("定理 11.4[4]","¬(p→q)\n¬q | 1,定理 11.4[4]"),
    ];
    for (id,text) in formula_Rule_Proofs{
        let proof = Proof::from_String(text,&section11_Library)
            .map_err(|error| format!("Positive proof [{id}]: {error}"))?;
        check_Proof(&proof).map_err(|error| format!("Positive proof [{id}]: {error}"))?;
        println!("Test: formula rule {id} positive proof: passed");
    }
    // Written by K3.1Pro
    // #endregion

    Ok(())
}