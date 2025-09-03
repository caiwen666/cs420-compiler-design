use std::fmt::format;
use std::io::{Result, Write};

use lang_c::ast::*;
use lang_c::span::Node;

use crate::write_base::*;

impl<T: WriteLine> WriteLine for Node<T> {
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        self.node.write_line(indent, write)
    }
}

impl<T: WriteString> WriteString for Node<T> {
    fn write_string(&self) -> String {
        self.node.write_string()
    }
}

impl WriteLine for TranslationUnit {
    /// VERY BIG HINT: You should start by understanding the [`writeln!`](https://doc.rust-lang.org/std/macro.writeln.html) macro.
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        let decl = &self.0;
        for d in decl {
            d.write_line(indent, write)?;
            writeln!(write)?;
        }
        Ok(())
    }
}

impl WriteLine for ExternalDeclaration {
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        write_indent(indent, write)?;
        match self {
            Self::Declaration(decl) => decl.write_line(indent, write),
            Self::StaticAssert(sa) => sa.write_line(indent, write),
            Self::FunctionDefinition(fd) => fd.write_line(indent, write),
        }
    }
}

impl WriteString for StaticAssert {
    fn write_string(&self) -> String {
        format!(
            "_Static_assert({}, {})", 
            self.expression.write_string(), 
            self.message.node.iter()
                .map(|s| format!("\"{}\"", s.escape_default()))
                .collect::<Vec<_>>()
                .join(" ")
        )
    }
}

impl WriteLine for StaticAssert {
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        write_indent(indent, write)?;
        writeln!(write, "{};", self.write_string())?;
        Ok(())
    }
}

impl WriteLine for FunctionDefinition {
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        write_indent(indent, write)?;
        writeln!(
            write,
            "{} {}", 
            self.specifiers
                .iter()
                .map(Node::write_string)
                .collect::<Vec<_>>()
                .join(" "),
            self.declarator.write_string()
        );
        self.statement.node.write_line(indent, write)?;
        Ok(())
    }
}

impl WriteLine for Statement {
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        match self {
            Statement::Labeled(v) => {
                write_indent(indent, write)?;
                let v = &v.node;
                match &v.label.node {
                    Label::Identifier(id) => writeln!(write, "{}: ", id.write_string())?,
                    Label::Case(expr) => writeln!(write, "case {}: ", expr.write_string())?,
                    Label::Default => writeln!(write, "default: ")?,
                    _ => unimplemented!(),
                }
                v.statement.node.write_line(indent, write)?;
            },
            Statement::Compound(vec) => {
                write_indent(indent, write)?;
                writeln!(write, "{{")?;
                for stmt in vec {
                    match &stmt.node {
                        BlockItem::Declaration(decl) => decl.write_line(indent + 1, write)?,
                        BlockItem::Statement(stmt) => stmt.write_line(indent + 1, write)?,
                        BlockItem::StaticAssert(sa) => sa.write_line(indent + 1, write)?,
                    }
                }
                write_indent(indent, write)?;
                writeln!(write, "}}")?;
            },
            Statement::Expression(expr) => {
                write_indent(indent, write)?;
                if let Some(expr) = expr {
                    writeln!(write, "{};", expr.write_string())?;
                } else {
                    writeln!(write, ";")?;
                }
            },
            Statement::If(v) => {
                write_indent(indent, write)?;
                let v = &v.node;
                writeln!(write, "if ({}) ", v.condition.write_string())?;
                v.then_statement.node.write_line(indent, write)?;
                if let Some(else_stmt) = &v.else_statement {
                    write_indent(indent, write)?;
                    writeln!(write, "else")?;
                    else_stmt.node.write_line(indent, write)?;
                }
            },
            Statement::Switch(v) => {
                write_indent(indent, write)?;
                let v = &v.node;
                writeln!(write, "switch ({}) ", v.expression.write_string())?;
                v.statement.node.write_line(indent, write)?;
            },
            Statement::While(node) => {
                write_indent(indent, write)?;
                let v = &node.node;
                writeln!(write, "while ({}) ", v.expression.write_string())?;
                v.statement.node.write_line(indent, write)?;
            },
            Statement::DoWhile(node) => {
                write_indent(indent, write)?;
                let v = &node.node;
                writeln!(write, "do ")?;
                v.statement.node.write_line(indent, write)?;
                write_indent(indent, write)?;
                writeln!(write, "while ({});", v.expression.write_string())?;
            },
            Statement::For(node) => {
                write_indent(indent, write)?;
                let v = &node.node;
                writeln!(
                    write, "for ({}; {}; {}) ",
                    match &v.initializer.node {
                        ForInitializer::Empty => "".to_string(),
                        ForInitializer::Expression(expr) => expr.write_string(),
                        ForInitializer::Declaration(decl) => decl.write_string(),
                        ForInitializer::StaticAssert(sa) => sa.write_string(),
                    },
                    match &v.condition {
                        Some(expr) => expr.write_string(),
                        None => "".to_string(),
                    },
                    match &v.step {
                        Some(expr) => expr.write_string(),
                        None => "".to_string(),
                    },
                )?;
                v.statement.node.write_line(indent, write)?;
            },
            Statement::Goto(node) => {
                write_indent(indent, write)?;
                writeln!(write, "goto {};", node.node.write_string())?;
            },
            Statement::Continue => {
                write_indent(indent, write)?;
                writeln!(write, "continue;")?;
            },
            Statement::Break => {
                write_indent(indent, write)?;
                writeln!(write, "break;")?;
            },
            Statement::Return(node) => {
                write_indent(indent, write)?;
                if let Some(expr) = &node {
                    writeln!(write, "return {};", expr.write_string())?;
                } else {
                    writeln!(write, "return;")?;
                }
            },
            _ => unimplemented!(),
        }
        Ok(())
    }
}

impl WriteString for DeclarationSpecifier {
    fn write_string(&self) -> String {
        match self {
            Self::StorageClass(v) => v.write_string(),
            Self::TypeQualifier(v) => v.write_string(),
            Self::TypeSpecifier(v) => v.write_string(),
            Self::Function(v) => v.write_string(),
            Self::Alignment(v) => v.write_string(),
            _ => unimplemented!(),
        }
    }
}

impl WriteString for InitializerListItem {
    fn write_string(&self) -> String {
        let v = self.initializer.node.write_string();
        if self.designation.is_empty() {
            v
        } else {
            format!(
                "{} = {}",
                self.designation
                    .iter()
                    .map(|d| {
                        match &d.node {
                            Designator::Index(expr) => format!("[{}]", expr.node.write_string()),
                            Designator::Member(id) => format!(".{}", id.node.write_string()),
                            _ => unimplemented!(),
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" "),
                v
            )
        }
    }
}

impl WriteLine for Declaration {
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        write_indent(indent, write)?;
        writeln!(write, "{};", self.write_string())?;
        Ok(())
    }
}

impl WriteString for Declaration {
    fn write_string(&self) -> String {
        let mut res = String::new();
        for spec in &self.specifiers {
            match &spec.node {
                DeclarationSpecifier::StorageClass(v) => 
                    res.push_str(format!("{} ", v.write_string()).as_str()),
                DeclarationSpecifier::TypeQualifier(v) => 
                    res.push_str(format!("{} ", v.write_string()).as_str()),
                DeclarationSpecifier::TypeSpecifier(v) => 
                    res.push_str(format!("{} ", v.write_string()).as_str()),
                DeclarationSpecifier::Function(v) => 
                    res.push_str(format!("{} ", v.write_string()).as_str()),
                DeclarationSpecifier::Alignment(v) => 
                    res.push_str(format!("{} ", v.write_string()).as_str()),
                _ => unimplemented!(),
            }
        }
        res.push_str(
            &self.declarators
                .iter()
                .map(|decl| {
                    let decl = &decl.node;
                    if let Some(init) = &decl.initializer {
                        format!("{} = {}", decl.declarator.write_string(), init.write_string())
                    } else {
                        decl.declarator.write_string()
                    }
                })
                .collect::<Vec<_>>()
                .join(", ")
        );
        res
    }
}

impl WriteString for StorageClassSpecifier {
    fn write_string(&self) -> String {
        match self {
            Self::Auto => "auto".to_string(),
            Self::Register => "register".to_string(),
            Self::Static => "static".to_string(),
            Self::Extern => "extern".to_string(),
            Self::Typedef => "typedef".to_string(),
            Self::ThreadLocal => "_Thread_local".to_string(),
        }
    }
}

impl WriteString for TypeSpecifier {
    fn write_string(&self) -> String {
        match self {
            Self::Void => "void".to_string(),
            Self::Char => "char".to_string(),
            Self::Short => "short".to_string(),
            Self::Int => "int".to_string(),
            Self::Long => "long".to_string(),
            Self::Float => "float".to_string(),
            Self::Double => "double".to_string(),
            Self::Signed => "signed".to_string(),
            Self::Unsigned => "unsigned".to_string(),
            Self::Bool => "_Bool".to_string(),
            Self::Complex => "_Complex".to_string(),
            Self::Atomic(v) => format!("_Atomic({})",v.write_string()),
            Self::Struct(v) => {
                let v= &v.node;
                let mut res = String::new();
                match v.kind.node {
                    StructKind::Struct => res.push_str("struct"),
                    StructKind::Union => res.push_str("union"),
                }
                if let Some(id) = &v.identifier {
                    res.push_str(" ");
                    res.push_str(&id.write_string());
                }
                if let Some(d) = &v.declarations{
                    res.push_str(" { ");
                    res.push_str(d.iter()
                        .map(|item| {
                            if let StructDeclaration::Field(field) = &item.node {
                                format!(
                                    "{} {}",
                                    field.node.specifiers.iter()
                                        .map(Node::write_string)
                                        .collect::<Vec<_>>()
                                        .join(" "),
                                    field.node.declarators.iter()
                                        .map(|i| i.node.declarator.write_string())
                                        .collect::<Vec<_>>()
                                        .join(", ")
                                )
                            } else {
                                "".to_string()
                            }
                        })
                        .collect::<Vec<_>>()
                        .join("; ")
                        .as_str()
                    );
                    if !d.is_empty() {
                        res.push_str(";");
                    }
                    res.push_str(" }");
                }
                res
            },
            Self::Enum(v) => {
                let mut res = "enum".to_string();
                if let Some(id) = &v.node.identifier {
                    res.push_str(" ");
                    res.push_str(id.node.write_string().as_str());
                }
                if !v.node.enumerators.is_empty() {
                    res.push_str(" { ");
                    res.push_str(
                        &v.node.enumerators.iter()
                            .map(|e| {
                                let mut id = e.node.identifier.node.write_string();
                                if let Some(expr) = &e.node.expression {
                                    format!("{} = {}", id, expr.node.write_string())
                                } else {
                                    id
                                }
                            })
                            .collect::<Vec<_>>()
                            .join(", ")
                    );
                    res.push_str(" }");
                }
                res
            },
            Self::TypedefName(v) => v.write_string(),
            _ => unimplemented!(),
        }
    }
}

impl WriteString for FunctionSpecifier {
    fn write_string(&self) -> String {
        match self {
            Self::Inline => "inline".to_string(),
            Self::Noreturn => "_Noreturn".to_string(),
        }
    }
}

impl WriteString for AlignmentSpecifier {
    fn write_string(&self) -> String {
        match self {
            Self::Type(v) => format!("_Alignas({})", v.write_string()),
            Self::Constant(v) => format!("_Alignas({})", v.write_string()),
        }
    }
}

impl WriteString for Expression {
    fn write_string(&self) -> String {
        match self {
            Self::Identifier(id) => id.write_string(),
            Self::Constant(c) => c.write_string(),
            Self::StringLiteral(v) => 
                v.node.iter()
                    .map(|s| format!("\"{}\"", s.escape_default()))
                    .collect::<Vec<_>>()
                    .join(" "),
            Self::GenericSelection(v) => 
                format!("_Generic({}, {})", 
                    v.node.expression.write_string(),
                    v.node.associations.iter()
                        .map(|t| {
                            match &t.node {
                                GenericAssociation::Type(gat) => 
                                    format!(
                                        "{}: {}", 
                                        gat.node.type_name.write_string(), 
                                        gat.node.expression.write_string()
                                    ),
                                GenericAssociation::Default(expr) =>
                                    format!("default: {}", expr.write_string()),
                            }

                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            Self::Member(v) => 
                match &v.node.operator.node {
                    MemberOperator::Direct => 
                        format!("({}).{}", v.node.expression.write_string(), v.node.identifier.write_string()),
                    MemberOperator::Indirect =>
                        format!("({})->{}", v.node.expression.write_string(), v.node.identifier.write_string())
                }
            Self::Call(v) => 
                format!("({})({})", 
                    v.node.callee.node.write_string(),
                    v.node.arguments.iter()
                        .map(|arg| arg.node.write_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            Self::CompoundLiteral(v) => 
                format!("({}){{ {} }}", 
                    v.node.type_name.write_string(),
                    v.node.initializer_list.iter()
                        .map(Node::write_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            Self::SizeOfTy(v) => format!("sizeof({})", v.node.0.write_string()),
            Self::SizeOfVal(v) => format!("sizeof({})", v.node.0.write_string()),
            Self::AlignOf(v) => format!("_Alignof({})", v.node.0.write_string()),
            Self::UnaryOperator(v) => {
                let v = &v.node;
                let operand = v.operand.node.write_string();
                match v.operator.node {
                    UnaryOperator::PostIncrement => format!("({})++", operand),
                    UnaryOperator::PostDecrement => format!("({})--", operand),
                    UnaryOperator::PreIncrement => format!("++({})", operand),
                    UnaryOperator::PreDecrement => format!("--({})", operand),
                    UnaryOperator::Address => format!("&({})", operand),
                    UnaryOperator::Indirection => format!("*({})", operand),
                    UnaryOperator::Plus => format!("+({})", operand),
                    UnaryOperator::Minus => format!("-({})", operand),
                    UnaryOperator::Complement => format!("~({})", operand),
                    UnaryOperator::Negate => format!("!({})", operand),
                }
            },
            Self::Cast(v) => format!("({})({})", v.node.type_name.write_string(), v.node.expression.write_string()),
            Self::BinaryOperator(v) => {
                let lhs = v.node.lhs.node.write_string();
                let rhs = v.node.rhs.node.write_string();
                match v.node.operator.node {
                    BinaryOperator::Index => format!("({})[{}]", lhs, rhs),
                    BinaryOperator::Multiply => format!("({}) * ({})", lhs, rhs),
                    BinaryOperator::Divide => format!("({}) / ({})", lhs, rhs),
                    BinaryOperator::Modulo => format!("({}) % ({})", lhs, rhs),
                    BinaryOperator::Plus => format!("({}) + ({})", lhs, rhs),
                    BinaryOperator::Minus => format!("({}) - ({})", lhs, rhs),
                    BinaryOperator::ShiftLeft => format!("({}) << ({})", lhs, rhs),
                    BinaryOperator::ShiftRight => format!("({}) >> ({})", lhs, rhs),
                    BinaryOperator::Less => format!("({}) < ({})", lhs, rhs),
                    BinaryOperator::Greater => format!("({}) > ({})", lhs, rhs),
                    BinaryOperator::LessOrEqual => format!("({}) <= ({})", lhs, rhs),
                    BinaryOperator::GreaterOrEqual => format!("({}) >= ({})", lhs, rhs),
                    BinaryOperator::Equals => format!("({}) == ({})", lhs, rhs),
                    BinaryOperator::NotEquals => format!("({}) != ({})", lhs, rhs),
                    BinaryOperator::BitwiseAnd => format!("({}) & ({})", lhs, rhs),
                    BinaryOperator::BitwiseXor => format!("({}) ^ ({})", lhs, rhs),
                    BinaryOperator::BitwiseOr => format!("({}) | ({})", lhs, rhs),
                    BinaryOperator::LogicalAnd => format!("({}) && ({})", lhs, rhs),
                    BinaryOperator::LogicalOr => format!("({}) || ({})", lhs, rhs),
                    BinaryOperator::Assign => format!("({}) = ({})", lhs, rhs),
                    BinaryOperator::AssignMultiply => format!("({}) *= ({})", lhs, rhs),
                    BinaryOperator::AssignDivide => format!("({}) /= ({})", lhs, rhs),
                    BinaryOperator::AssignModulo => format!("({}) %= ({})", lhs, rhs),
                    BinaryOperator::AssignPlus => format!("({}) += ({})", lhs, rhs),
                    BinaryOperator::AssignMinus => format!("({}) -= ({})", lhs, rhs),
                    BinaryOperator::AssignShiftLeft => format!("({}) <<= ({})", lhs, rhs),
                    BinaryOperator::AssignShiftRight => format!("({}) >>= ({})", lhs, rhs),
                    BinaryOperator::AssignBitwiseAnd => format!("({}) &= ({})", lhs, rhs),
                    BinaryOperator::AssignBitwiseXor => format!("({}) ^= ({})", lhs, rhs),
                    BinaryOperator::AssignBitwiseOr => format!("({}) |= ({})", lhs, rhs),
                }
            },
            Self::Conditional(v) => 
                format!("({}) ? ({}) : ({})", 
                    v.node.condition.write_string(), 
                    v.node.then_expression.write_string(), 
                    v.node.else_expression.write_string()
                ),
            Self::Comma(v) => 
                format!(
                    "({})",
                    v.iter()
                        .map(Node::write_string)
                        .collect::<Vec<_>>()
                        .join(", "),
                ),
                
            Self::OffsetOf(_) => unimplemented!(),
            Self::VaArg(v) => unimplemented!(),
            Self::Statement(v) => unimplemented!(),
        }
    }
}

impl WriteString for Constant {
    fn write_string(&self) -> String {
        match self {
            Self::Integer(v) => {
                let mut res = String::new();
                match v.base {
                    IntegerBase::Binary => res.push_str("0b"),
                    IntegerBase::Octal => res.push_str("0"),
                    IntegerBase::Hexadecimal => res.push_str("0x"),
                    _ => {}
                }
                res.push_str(&v.number);
                if v.suffix.unsigned {
                    res.push_str("u");
                }
                match v.suffix.size {
                    IntegerSize::Long => res.push_str("l"),
                    IntegerSize::LongLong => res.push_str("ll"),
                    _ => {}
                }
                res
            },
            Self::Float(v) => {
                let mut res = String::new();
                if v.base == FloatBase::Hexadecimal {
                    res.push_str("0x");
                }
                res.push_str(&v.number);
                match v.suffix.format {
                    FloatFormat::Float => res.push_str("f"),
                    FloatFormat::LongDouble => res.push_str("l"),
                    _ => {}
                }
                res
            },
            Self::Character(v) => format!("'{}'", v.escape_default()),
        }
    }
}

impl WriteString for TypeName {
    fn write_string(&self) -> String {
        let mut res = self.specifiers
            .iter()
            .map(|s| s.write_string())
            .collect::<Vec<_>>()
            .join(" ");
        if let Some(d) = &self.declarator {
            res.push_str(" ");
            res.push_str(&d.write_string());
        }
        res
    }
}

impl WriteString for SpecifierQualifier {
    fn write_string(&self) -> String {
        match self {
            Self::TypeSpecifier(ts) => ts.write_string(),
            Self::TypeQualifier(tq) => tq.write_string(),
            _ => unimplemented!(),
        }
    }
}

impl WriteString for Declarator {
    fn write_string(&self) -> String {
        let mut res = String::new();
        let mut flag = false; // 前面是否有内容
        // 先打印指针修饰
        for d in &self.derived {
            if flag {
                res.push_str(" ");
            }
            flag = true;
            if let DerivedDeclarator::Pointer(p) = &d.node {
                res.push_str("*");
                for v in p {
                    let v = &v.node;
                    match v {
                        PointerQualifier::TypeQualifier(tq) => {
                            res.push_str(tq.write_string().as_str());
                        }
                        _ => unimplemented!(),
                    }
                }
            }
        }
        match &self.kind.node {
            DeclaratorKind::Identifier(id) => {
                if flag {
                    res.push_str(" ");
                }
                res.push_str(&id.write_string());
                flag = true;
            }
            DeclaratorKind::Declarator(d) => {
                if flag {
                    res.push_str(" ");
                }
                res.push_str("(");
                res.push_str(&d.write_string());
                res.push_str(")");
                flag = true;
            }
            DeclaratorKind::Abstract => {}
        }
        // 再打印其他修饰
        for d in &self.derived {
            if flag {
                res.push_str(" ");
            }
            flag = true;
            match &d.node {
                DerivedDeclarator::Pointer(_) => {}
                DerivedDeclarator::Array(v) => {
                    let v = &v.node;
                    res.push_str("[");
                    if !v.qualifiers.is_empty() {
                        res.push_str(
                            &v.qualifiers
                                .iter()
                                .map(Node::write_string)
                                .collect::<Vec<_>>()
                                .join(" ")
                        );
                        res.push_str(" ");
                    }
                    match &v.size {
                        ArraySize::StaticExpression(expr) => {
                            res.push_str(format!("static {}", expr.write_string()).as_str());
                        },
                        ArraySize::VariableUnknown => res.push_str("*"),
                        ArraySize::VariableExpression(expr) => res.push_str(expr.write_string().as_str()),
                        _ => {}
                    }
                    res.push_str("]");
                }
                DerivedDeclarator::Function(v) => {
                    let v = &v.node;
                    res.push_str("(");
                    res.push_str(
                        v.parameters
                            .iter()
                            .map(|item| {
                                let item = &item.node;
                                if let Some(decl) = &item.declarator {
                                    format!(
                                        "{} {}",
                                        item.specifiers.iter()
                                            .map(Node::write_string)
                                            .collect::<Vec<_>>()
                                            .join(" "),
                                        decl.write_string()
                                    )
                                } else {
                                    item.specifiers.iter()
                                        .map(Node::write_string)
                                        .collect::<Vec<_>>()
                                        .join(" ")
                                }
                            })
                            .collect::<Vec<_>>()
                            .join(", ")
                            .as_str()
                    );
                    if v.ellipsis == Ellipsis::Some {
                        if !v.parameters.is_empty() {
                            res.push_str(", ...");
                        } else {
                            res.push_str("...");
                        }
                    }
                    res.push_str(")");
                }
                DerivedDeclarator::KRFunction(v) => {
                    res.push_str("(");
                    res.push_str(
                        v.iter()
                            .map(Node::write_string)
                            .collect::<Vec<_>>()
                            .join(", ")
                            .as_str()
                    );
                    res.push_str(")");
                }
                _ => unimplemented!()
            }
        }
        res
    }
}

impl WriteString for TypeQualifier {
    fn write_string(&self) -> String {
        match self {
            Self::Const => "const".to_string(),
            Self::Restrict => "restrict".to_string(),
            Self::Volatile => "volatile".to_string(),
            Self::Atomic => "_Atomic".to_string(),
            _ => unimplemented!(),
        }
    }
}

impl WriteString for Identifier {
    fn write_string(&self) -> String {
        self.name.clone()
    }
}

impl WriteString for Initializer {
    fn write_string(&self) -> String {
        match self {
            Self::Expression(expr) => expr.node.write_string(),
            Self::List(v) => 
                format!("{{ {} }}", 
                    v.iter()
                        .map(Node::write_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
        }
    }
}
