use num_bigint::BigInt;
use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Expression {
    Number(BigInt),
    Variable(String),
    Negate(Box<Expression>),
    Add(Box<Expression>, Box<Expression>),
    Subtract(Box<Expression>, Box<Expression>),
    Multiply(Box<Expression>, Box<Expression>),
    Divide(Box<Expression>, Box<Expression>),
    Power(Box<Expression>, u32),
}

impl Expression {
    pub fn variables(&self) -> Vec<String> {
        let mut variables = BTreeSet::new();
        self.collect_variables(&mut variables);
        variables.into_iter().collect()
    }

    fn collect_variables(&self, variables: &mut BTreeSet<String>) {
        match self {
            Expression::Number(_) => {}

            Expression::Variable(name) => {
                variables.insert(name.clone());
            }

            Expression::Negate(expr) | Expression::Power(expr, _) => {
                expr.collect_variables(variables);
            }

            Expression::Add(lhs, rhs)
            | Expression::Subtract(lhs, rhs)
            | Expression::Multiply(lhs, rhs)
            | Expression::Divide(lhs, rhs) => {
                lhs.collect_variables(variables);
                rhs.collect_variables(variables);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn variable(name: &str) -> Box<Expression> {
        Box::new(Expression::Variable(name.to_string()))
    }

    #[test]
    fn variables_are_sorted_and_unique() {
        // (z + a) * (b - z)
        let expression = Expression::Multiply(
            Box::new(Expression::Add(variable("z"), variable("a"))),
            Box::new(Expression::Subtract(variable("b"), variable("z"))),
        );
        assert_eq!(expression.variables(), ["a", "b", "z"]);
    }

    #[test]
    fn variables_are_found_under_every_kind_of_node() {
        // (-x)^2 / y
        let negated = Box::new(Expression::Negate(variable("x")));
        let power = Box::new(Expression::Power(negated, 2));
        let expression = Expression::Divide(power, variable("y"));
        assert_eq!(expression.variables(), ["x", "y"]);
    }

    #[test]
    fn number_has_no_variables() {
        assert!(Expression::Number(BigInt::from(5)).variables().is_empty());
    }
}
