pub type Name = String;

// verify program = prove program space is well-formed (non empty)

#[derive(Debug, PartialEq, Eq, Hash)]
pub enum Space {
  /// Atom, 0-space
  Point(Name),
  /// Something we trust, an opaque space
  Axiom(Name),
  Sum(Sum),
  Match {
    target: Sum,
    cases: Vec<Space>,
  },
  Product(Product),
  Select {
    product: Product,
    index: Name,
  },
  Arrow(Arrow),
  Apply {
    arrow: Arrow,
    argument: Box<Space>,
  },
  Named(Name, Box<Space>),
  // todo: strange thing: constraint is an Arrow with Space on the left and Prop on the right
  // todo: use fibers here?
  // todo: tighten/widen space?
  Constrained(Box<Space>, Prop),
  Ref(Name),
}

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct Sum(pub Vec<Space>);

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct Product(pub Vec<(Name, Space)>);

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct Arrow {
  pub domain: Box<Space>,
  pub codomain: Box<Space>,
  pub body: Box<Space>,
}

#[derive(Debug, PartialEq, Eq, Hash)]
pub enum Prop {
  Subspace(Box<Space>, Box<Space>),
}

mod tests {
  use super::*;

  #[test]
  fn test_sum() {
    let bool = Space::Sum(Sum(vec![Space::Point("True".to_string()), Space::Point("False".to_string())]));
    let weather = Space::Sum(Sum(vec![Space::Point("Sunny".to_string()), Space::Point("Rainy".to_string())]));
    let go_out_with_umbrella_free = Space::Product(Product(vec![("weather".to_string(), weather), ("go_out_with_umbrella".to_string(), bool)]));
    let go_out_with_umbrella = Space::Constrained(Box::new(go_out_with_umbrella_free), Prop::Subspace(go_out_with_umbrella_free, Space::Product(Product(vec![("weather".to_string(), weather), ("bool".to_string(), bool)]))));
  }
}