struct Yarp {
    context: Context,
}

struct Context {}

impl Yarp {
    fn reduce(&mut self, rule: Rule) -> NonTerminal {
        match rule {
            Rule::LineRule(line_rule) => {
                NonTerminal::Line(Line::new(&line_rule, &mut self.context))
            }
            Rule::ExprRule(expr_rule) => {
                NonTerminal::Expr(Expr::new(&expr_rule, &mut self.context))
            }
        }
    }
}

enum NonTerminal {
    Line(Line),
    Expr(Expr),
}

struct Line {
    rule: LineRule,
}

struct Expr {
    rule: ExprRule,
    val: f32,
}

enum Rule {
    LineRule(LineRule),
    ExprRule(ExprRule),
}

enum LineRule {
    Rule1(Box<Expr>),
    Rule2(),
    Rule3(),
}

enum ExprRule {
    Rule1(Box<Expr>, Box<Expr>),
    Rule2(Box<Expr>, Box<Expr>),
    Rule3(Box<Expr>, Box<Expr>),
    Rule4(Box<Expr>),
}

impl Line {
    fn new(line_rule: &LineRule, context: &mut Context) -> Self {
        match line_rule {
            LineRule::Rule1(expr1) => Self::rule_1(expr1, context),
            LineRule::Rule2() => Self::rule_2(context),
            LineRule::Rule3() => Self::rule_3(context),
        }
    }

    fn rule_1(expr1: &Expr, context: &mut Context) -> Self {
        todo!()
    }

    fn rule_2(context: &mut Context) -> Self {
        todo!()
    }

    fn rule_3(context: &mut Context) -> Self {
        todo!()
    }
}

impl Expr {
    fn new(expr_rule: &ExprRule, context: &mut Context) -> Self {
        match expr_rule {
            ExprRule::Rule1(expr1, expr2) => Self::rule_1(expr1, expr2, context),
            ExprRule::Rule2(expr1, expr2) => Self::rule_2(expr1, expr2, context),
            ExprRule::Rule3(expr1, expr2) => Self::rule_3(expr1, expr2, context),
            ExprRule::Rule4(expr1) => Self::rule_4(expr1, context),
        }
    }

    fn rule_1(expr1: &Expr, expr2: &Expr, context: &mut Context) -> Self {
        todo!()
    }

    fn rule_2(expr1: &Expr, expr2: &Expr, context: &mut Context) -> Self {
        todo!()
    }

    fn rule_3(expr1: &Expr, expr2: &Expr, context: &mut Context) -> Self {
        todo!()
    }

    fn rule_4(expr1: &Expr, context: &mut Context) -> Self {
        todo!()
    }
}

// Allow synthesized attribute only

// L ->
// | E '\n' { print(E.val) }
// | '\n'
// | $
// E ->
// | E '+' E { E.val = E1.val + E2.val }
// | E '-' E { E.val = E1.val + E2.val }
// | E '*' E { E.val = E1.val + E2.val }
// | '(' E ')' { E.val = E1.val + E2.val }
