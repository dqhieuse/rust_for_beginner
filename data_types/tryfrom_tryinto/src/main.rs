use std::convert::TryFrom;
use std::convert::TryInto;

#[derive(Debug, PartialEq)]
struct EvenNumber(i32);

impl TryFrom<i32> for EvenNumber {
    type Error = ();

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if value % 2 == 0 {
            Ok(EvenNumber(value))
        } else {
            Err(())
        }
    }
}

fn main() {
    // Try From
    assert_eq!(EvenNumber::try_from(32), Ok(EvenNumber(32)));
    assert_eq!(EvenNumber::try_from(9), Err(()));

    // Try Into
    // Triển khai try_from của kiểu dữ liệu sẽ nạp vào  
    let result: Result<EvenNumber, ()> = 9i32.try_into();
    assert_eq!(result, Ok(EvenNumber(8)));
    let result: Result<EvenNumber, ()> = 25i32.try_into();
    assert_eq!(result, Err(()));
}
