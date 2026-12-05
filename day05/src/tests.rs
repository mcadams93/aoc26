use super::*;

#[test]
fn test_append() {
    {
        let append = Append::new(1);
        assert_eq!(append.perform(0), 1);
        assert_eq!(append.perform(1), 11);
    }

    {
        let append = Append::new(0);
        assert_eq!(append.perform(1), 10);
        assert_eq!(append.perform(10), 100);
    }
}

#[test]
fn test_multiply() {
    {
        let multiply = Multiply::new(0);
        assert_eq!(multiply.perform(1), 0);
        assert_eq!(multiply.perform(100), 0);
    }
    {
        let multiply = Multiply::new(10);
        assert_eq!(multiply.perform(0), 0);
        assert_eq!(multiply.perform(1), 10);
        assert_eq!(multiply.perform(100), 1000);
    }
}

#[test]
fn test_divide() {
    {
        let divide = Divide::new(0);
        assert_eq!(divide.perform(10), 0);
    }
    {
        let divide = Divide::new(3);
        assert_eq!(divide.perform(10), 3);
        assert_eq!(divide.perform(3), 1);
    }
}

#[test]
fn test_replace() {
    let replace = Replace::new('0', '9');
    assert_eq!(replace.perform(0), 9);
    assert_eq!(replace.perform(1), 1);
    assert_eq!(replace.perform(10), 19);
}

#[test]
fn test_octal() {
    let octal = Octal::new();
    assert_eq!(octal.perform(123), 173);
    assert_eq!(octal.perform(173), 255);
}

#[test]
fn test_backspace() {
    let backspace = Backspace::new();
    assert_eq!(backspace.perform(0), 0);
    assert_eq!(backspace.perform(10), 1);
    assert_eq!(backspace.perform(101), 10);
}

#[test]
fn test_new_instructions() {
    let bksp = Instruction::new("[bksp]");
    assert!(matches!(bksp, Instruction::Backspace { .. }));

    let oct = Instruction::new("[oct]");
    assert!(matches!(oct, Instruction::Octal { .. }));

    let append = Instruction::new("[10]");
    assert!(matches!(append, Instruction::Append(Append { value: 10 })));

    let multiply = Instruction::new("[*10]");
    assert!(matches!(
        multiply,
        Instruction::Multiply(Multiply { value: 10 })
    ));

    let divide = Instruction::new("[/10]");
    assert!(matches!(divide, Instruction::Divide(Divide { value: 10 })));

    let replace = Instruction::new("[0->9]");
    assert!(matches!(replace, Instruction::Replace(Replace { key:'0', value:'9' })));
}
