# Planned Features for Sycamore
- `defer`
- Structs and Anonymous Structs
- match
- Sum Types
- Option and Result Types
- References, Lifetimes, and QoL
- Traits and Generics
- Affine and Linear Types
- compile-time executable code

## Structs and Anonymous Structs

```
type Foo struct {
    a: s32,
    b: s32,
}
```

Anonymous Struct Types can be defined for functions
```
fn foo(settings: {read: bool, write: bool, create: bool}) = File {
    if settings.read {
        ..
    }
    if settings.write {
        ..
    }
    ..
}
```

Anonymous Struct Values can be initialized easily
```
let y = 1;
let coord = {x: 1, y};
coord.x += 1;
coord.y -= 1;
```

Functions with Anonymous Struct parameters can be splayed with the `..` operator:
```
fn foo(..: {read: bool, write: bool, create: bool}) = File {
    if read {
        ..
    }
    if write {
        ..
    }
    ..
}
```
The compiler will give an error if splaying causes a name conflict

Because Sycamore does not support implicit returns, `{x}` is not ambiguous between an Anonymous Struct and a Scoped Statement returning a value.

## Match

In a match statement, you can create a binding with `let`.  If you want to do bitwise or instead of a pattern guard, wrap the expression in curly braces.  When matching an enum, because we don't have to worry about accidentally creating a Binding, you can forego the `Enum::`.  `_` and `..` are still used for discards in pattern matching

```
match foo {
    A => ..,
    B1 | B2 => ..,
    let b is B3 | B4 => ..,
    let x if pred(x) => ..,
    let x is Foo if other_pred(x) => ..,
    C(let a) => ..,
    D{ x: let a, let y, ..} => ..,
    E(5..=10) => ..,
    F(let x is %% 2 == 0) => ..,
    G(let m where method() is { f1 is .. }) => ..,
    H(1 | 2) => ..,
    H({1 | 2}) => ..,
    let _ => ..,
}
```

## Sum Types

```
type Foo enum {
    A,
    B,
    C
}

type Bar enum {
    Foo(Foo),
    Coord { a: s32, b: s32 }
}
```
Enums under the hood are represented as an id and a union of the variants' types.

Anonymous Enums can be created with the syntax `A | B | ..` where A and B are both Enums.  The resulting Enum type has the size of the largest Enum used to construct the type, and ids are mapped to operand variants.  For example, given `Foo | Bar` (where Foo has variants A with id 0, B with id 1 and Bar has variants C with id 0, D with id 1), `Foo | Bar` has variants A with id 0, B with id 1, C with id 2, and D with id 3.  You can match on a variant like so:
```
match x {
    Foo::A => ..,
    Foo::B => ..,
    Bar::C => ..,
    Bar::D => ..
}
```
or with the shorthand and let binding:
```
match x {
    A => ..,
    B => ..,
    C => ..,
    let x is Bar => ..
}
```

Anonymous Enum values can only produce pointers/references of the type of the Anonymous Enum, potentially with refinements.  So a `(Foo | Bar)` can create a reference `@(Foo | Bar) is Foo`, but not a `@Foo`.

TODO: Consider directives `$nest` and `$flat`.  These directives determine how values of the Anonymous enum is stored in memory, which determines how and what references can be made for data.  `$nest` allows for normal pointers/references to be made with the caveat of increase memory footprint for bindings of this type as well as more checking during match statements and pattern matching.  `$flat` allows for transform pointers/references `@|T|` which are wide pointers with extra data to help read a value as a simple more useful type.

## Option and Result Types

There will be `Option(T)` and `Result(T, E)` types, but also sugar to express these types more succinctly:
- `T?` = `Option(T)`
- `T/E` = `Result(T, E)`

## References, Lifetimes, and QoL

Pointers in Sycamore are already non-null, so the only difference between a Reference and a Pointer is that References are ensured by the compiler to always be valid.  Pointers are a little more powerful in the sense you can do pointer arithmetic and pointer casting, but the tradeoff is dereferencing and doing arithmetic with pointers is unsafe and requires #unsafe contexts and manual safety verification, where as References are for the everyday use and are easier and safer to use.

To ensure that references are always valid, references have a compile time lifetime that is checked whenever operating on references.  Lifetime relationships can be explicitly defined in functions and structs guiding the compiler when evaluating lifetimes.

```
// 'a tells the compiler that a and b will have related lifetimes
type Foo('a) struct {
    a: @'a s32,
    b: @'a s32,
}

// 'a tells the compiler that the data in Foo will have a related lifetime to the parameters
fn bar('a)(a: @'a s32, b: @'a s32) = Foo('a) {
    return Foo { a, b };
}
```

In Sycamore, lifetimes are made to be a lot more convenient than in rust.  For example, there are a couple built in lifetimes to make certain patterns easier:

The `'same` lifetime gives all references without a predefined lifetime the same lifetime
```
type Foo('same, 'b) struct {
    a: @s32,
    b: @s32,
    c: @'b s32,
}
```
is equivalent to:
```
type Foo('a, 'b) struct {
    a: @'a s32,
    b: @'a s32,
    c: @'b s32,
}
```

The `'self` lifetime means the reference is tied to a value owned by the Owner which is useful in self referencing structs:
```
type Foo struct {
    dynamic_array: Dar(s32),
    index: uint,
    current_value: @'self s32
}
```

By default, each reference in a struct is given a separate lifetime automatically, so:
```
type Foo struct {
    a: @s32,
    b: @s32,
}
```
is equivalent to:
```
type Foo('s1, 's2) struct {
    a: @'s1 s32,
    b: @'s2 s32,
}
```

Lifetimes are also automatically generated for functions.  The compiler statically analyzes a Sycamore project on a package level.  During one of the stages of compilation, a dependency graph of every function is created and the validation stage works from leaf to root on the dependency graph to evaluate the lifetimes of every function.  In the case of a cycle, we partially evaluate functions with exit branches that do not reference another function in the cycle, then we can fully evaluate the cycle.

The compiler marks each parameter reference with a unique lifetime and each output reference with a unique lifetime as well.  The compiler will determine lifetime bounds based off the function.  Let's look at an example:

```
type Foo struct {
    a: @s32,
    b: @s32,
}

type FooMut struct {
    a: @mut s32,
    b: @mut s32,
}

fn bar(a: @mut s32, b: @mut s32) = Foo {
    let foo = FooMut { a, b };
    let FooMut { shdw a, shdw b } = baz(foo);
    return Foo { a: b, b: a }
}

fn baz(mut foo: FooMut) = FooMut {
    foo.a += 1;
    foo.b += 1;
    return foo;
}
```

So Foo is really Foo('s1, 's2) and FooMut is FooMut('s1, 's2).  bar depends on baz so we evaluate baz first.  There are two input lifetimes and two output lifetimes, so we can rewrite our baz function with the following definition `fn baz('i1, 'i2, 'o1, 'o2)(mut foo: FooMut('i1, 'i2)) = FooMut('o1, 'o2)`.  We give foo lifetime bounds of ('i1, 'i2), and we return foo which means are return value will have lifetime bounds of ('i1, 'i2), we compare that to our output lifetimes ('o1, 'o2) and see that 'i1 > 'o1 and 'i2 > 'o2, so then the compiler treats baz as:
```
fn baz('i1, 'i2, 'o1, 'o2)(mut foo: FooMut('i1, 'i2)) = FooMut('o1, 'o2)
where
    'i1 > 'o1,
    'i2 > 'o2,
{
    foo.a += 1;
    foo.b += 1;
    return foo;
}
```
Now we can use this lifetime definition for bar.  We go through the same process and start with the definition `fn bar('i1, 'i2, 'o1, 'o2)(a: @'i1 mut s32, b: @'i2 mut s32) = Foo('o1, 'o2)`.  The binding foo we can give the lifetime bounds ('i1, 'i2), so then we call baz.  Here we generate two more lifetimes ('a1_1, 'a1_2) such that 'i1 > 'a1_1 and 'i2 > 'a1_2 and we prescribe our shadowed a and b with those lifetimes.  Then we create a new Foo where a has the lifetime of 'a1_2 and b 'a1_1, so our output has the lifetimes ('a1_2, 'a1_1).  We can now insinuate that 'a1_2 > 'o1 and 'a1_1 > 'o2.  We now have the following definition `fn bar('i1, 'i2, 'a1_1, 'a1_2, 'o1, 'o2)(a: @'i1 mut s32, b: @'i2 mut s32) = Foo('o1, 'o2) where 'i1 > 'a1_1, 'i2 > 'a1_2, 'a1_1 > 'o2, 'a1_2 > 'o1`.  We can compress by generating a dependency graph and reducing the graph.  When we have 'a > 'b and 'b > 'c, we can replace them with 'a > 'c, thus shrinking our outputted definition to `fn bar('i1, 'i2, 'a1_1, 'a1_2, 'o1, 'o2)(a: @'i1 mut s32, b: @'i2 mut s32) = Foo('o1, 'o2) where 'i1 > 'o2, 'i2 > 'o1`.

Lifetime Evaluation Data is stored in the same build directory that's used for incremental builds, so we can avoid reevaluation of large branches on the function dependency graph

To prevent invisible breaking API Changes, public functions and public trait functions require explicit lifetime annotations.

# Planned Weird Features for Sycamore

- Operations and Modifiers
- binding aliases
- explicit shadowing of bindings
- function tags
- unused marker
- Refinement Types

## Operations and Modifiers

Binary Operations

| Sym  | Op      |
+------+---------+
| +    | add     |
| -    | sub     |
| *    | mul     |
| /    | div     |
| %    | mod     |
| %%   | rem     |
| &    | band    |
| \|   | bor     |
| &&   | land    |
| \|\| | lor[^1] |
| </>  | xor[^1] |
| <<   | shl     |
| <<%  | rotl    |
| >>   | shr     |
| >>%  | rotr    |
| <    | lt[^2]  |
| <=   | le[^2]  |
| >    | gt[^2]  |
| >=   | ge[^2]  |
| ==   | eq[^2]  |
| !=   | ne[^2]  |

[^1]: Binary Operator acting on Boolean values
[^2]: Binary Operator comparing two values returning a boolean

Unary Operations
| Sym | Op    | Fix  |
+-----+-------+------+
| -   | neg   | pre  |
| ~   | not   | pre  |
| ^   | deref | post |
| @   | ref   | post |
| !   | into  | post |

`!` is a terse explicit auto cast

Operator Modifiers
| Sym | Mod    |
+-----+--------+
| .   | float  |
| +   | group  |
| `   | unsafe |
| '   | custom |

Note: Modifiers can only be applied to non-comparison binary operators

### Float Modifier
A Float Modifier means the operation can only happen between two floats
```
6.9 +. 420.0;
420.0 - 6.9; // This Errors because `-` can only be applied to integer types
```

### Group Modifier
A Group Modifier means the operation can only happen between two group types such as arrays, slices, dynamic arrays, etc.

Operations will take on different meanings in a group modifier context:

| Sym  | Op                   |
+------+----------------------+
| ++   | concat               |
| -+   | difference           |
| *+   | cartesian product    |
| /+   | zip                  |
| %+   | windows[^3]          |
| &+   | intersection         |
| \|+  | union                |
| </>+ | symmetric difference |

[^3]: Does not act on two group type objects, but instead acts on a group type object and an integer

Note: chunks was once considered for `%%+`, however there are so many different ways to implement chunks (return type is a Cry as to include the remainder?  leave out the remainder?  wouldn't `%%+` be better for remainder than for chunks?)

### Unsafe Modifier
An Unsafe Modifier means the operation can only happen in unsafe contexts such as pointer arithmetic.

```
let a = [1, 2, 3];
let c` = #unsafe a@ +` 2;
```

### Custom Modifier
A Custom Modifier means the operation has been defined by a user or library between the two specific types.

The Cartesian Product and the Float Multiply operators wer redefined for (Vec3, Vec3) pair of types as a Cross Product and Dot Product.  The Custom Modifier signifies that custom code is running
```
let v = Vec3::new(1., 1., 1.);
let w = Vec3::new(-1., -1., -1.);
let u = v *+' w;
let s = v *.' w;
```

### Context Based Operations

For the basic operations, we can enforce specific behavior when it comes to overflow and underflow using built-in tags.  The #wrap context ensures that values wrap on overflow or underflow.  The #clamp context ensures that values are clamped.  The #noflow context ensures that the program panics is the operation results in an overflow or underflow.  #noflow also requires the #panic! context.  There is also the #unflow\` context, which will not panic, but the compiler will treat the operations as if they won't overflow or underflow; an overflowing or underflowing operation in a #unflow\` context is Undefined Behavior, therefore the #unflow` context requires the #unsafe context.

During Debug builds, untagged operations can panic on overflow and underflow, but the compiler will not treat it as a panicable operation.  In Release Builds, untagged operations are treated as #unflow\` instead.  The default behavior can be modified with a `$default_untagged_operation_behavior(#tag)` or you can force explicit tagged operations with a `$explicit_tagged_operations(true)` at the project head.

## Binding Aliases

When a Binding is defined, extra aliases can be defined as well.  You can use this to make certain expressions more terse while still giving the option for verbosity and explicitness in others.  A LSP would allow a user to hover over an alias and see a more verbose and informative corresponding name.

```
let slope alias m = line.get_slope();
let y_intercept alias b = line.get_intercept();
let value = m * x + b;

let inverse_slope alias m' = -1. /. slope;
let inverse_intercept alias b' = -m' * b;
let value' = m' * x + b';
```

## Explicit Shadowing of Bindings

Bindings can be shadowed but only if the `shdw` keyword is used, otherwise an error will occur.  Shadowing can be very useful but can also introduce bugs where the wrong value can be used.  To alleviate those issues, shadowing is explicit.

```
let x = 69;
print("{x}"); // prints 69
let shdw x = 420;
print("{x}"); // prints 420
```

## Function Tags

Functions can be defined with custom tags forcing every call of that function to be in a context that explicitly states that functions tags.  For example, functions can be tagged #unsafe so in order to call an #unsafe function, you need to call it inside of a #unsafe context.

Tag Contexts can be defined in a lot of different situtations for ease of use.  The following examples assume `foo` is an #unsafe function:
- a block: `#unsafe { foo(); }`
- an expression or statement: `#unsafe foo();`
- the condition of a scoped statement[^4]: `if #unsafe foo() { /* body */ }`
- the body of a scoped statement[^4]: `if true #unsafe { foo(); }`

[^4]: Scoped Statements include if, else if, else, for, and while

Function tags with a `!` at the end are infectious tags meaning they are infectious upwards, requiring that every function that calls a function with that tag must also have that tag.  The built in #panic! tag is an infectious tag, ensuring that all functions that can panic are explicitly defined to be able to panic.

Function tags with a `=` at the beginning are closed tags meaning they are infectious downwards, requiring that every function called and every operation performed also has the tag.  The built in #=pure tag is a closed tag, ensuring that a pure function has no impure function calls or impure operations.

Function Tags can be used to express intent of a function and can be used to force users to consider using that function as well as the context required to run that function.  For example, a team can mark a function with #intense saying this function is a performance intensive operation and should not be ran in hot loops.

## Unused Marker

Bindings and Parameters can be marked with the `unused` keyword to tell the compiler to not warn the user if said binding or parameter is not used.  I favor this approach as opposed to rust prefixing identifiers with `_` is because in the rust situation you're changing the name of the identifier which can change a library's public facing API as well as make future features that utilize binding or parameter names less ideal because they can break a library's API.

```
fn foo(unused x: s32) = s32 {
    return 69;
}
```

```
let unused result = operation();
```

The `unused` keyword can also be used as a discard pattern:

```
let unused = Operation();
```

## Refinement Types

Primitive Types can have extra bounds evaluated at compile time that can be utilized by the type system.  For example, we can have an `s32` with a bound saying it must be between 0 and 10 inclusive, resulting in a refined type `s32 is 0..=10`.  A binding's type is refined in specific cases.  For example with our s32, we can have:
```
let x = Random::rand_sint();
if x >= 0 {
    // a scope, x: s32 is 0..<
    ..
    if x < 11 {
        // b scope, x: s32 is 0..=10
        ..
    }
}
// after scope, x: s32
```

and x will have an initial type of `s32`, however in the first if statement's scope, "a", x will have the type `s32 is 0..<` because x has been evaluated to always be greater or equal to 0 in that scope.  In the second if statement's scope, "b", we inherit the refined type from "a" and we combine the refinement `s32 is ..=10` to get `s32 is 0..=10`.

Here's a list of primitive refinements:
- Exact
  - `any is a`
- Ranges
  - `integer is a..<`
  - `integer is ..=a` *Note: `..<(a+1)` is equivalent
  - `integer is a..=b`
  - `float is a..<`
  - `float is ..<a`
  - `float is ..=a`
  - `float is a..<b`
  - `float is a..=b`
- Modular
  - `integer is %% a == b`
  - `integer is %% a != b` *Note: `%% 2 == 1` and `%% 2 != 0` and vice versa are equivalent but this type of refinement reduction only happens when a is 2
- Array
  - `array is [.. is ..] T is ..` *Note: N in `[N]T` is also a refinement pattern here and can use integer refinement patterns
- Tuple, Struct, Anonymous Struct
  - `tuple is (T1 is .., T2 is .., ..)`
  - `struct is Struct {f1 is .., f2 is .., ..}`
  - `anon is {f1 is .., f2 is .., ..}`
- Enum
  - `enum is UnitVariant`
  - `enum is TupleVariant(T1 is .., T2 is .., ..)`
  - `enum is StructVariant {f1 is .., f2 is .., ..}`
  - `enum is Variant1 | Variant2 | ..`
- Refs
  - `ref^ is ..` *Note for @T, the refinement pattern type must be T
- Methods
  - `value where method(args..) is ..` *Note: all arguments must be const and the refinement pattern type must match the return type
  - `value where method1(args1..).method2(args2..).method3(args3..).. is ..`
  - `value where fun(preargs.., value, postargs..) is ..`
- Combinations
  - `type is .. && .. && ...`
  - `type where .. is .. && .. is .. && ...`
  - `type is .. && .. && ... where .. is .. && .. is .. && ...`

Functions can accept and return refined types.  To avoid readability issues, parameter types cannot have their refinements defined in the parameter and must instead be defined in the where clause using the parameters name in place of the type or the return keyword for the output type:
```
const THREE: s32 = 3;

fn foo(a: T, b: U, c: s32) = V where
    a is .. && .. where .. is .. && .. is ..,
    b is U {
        x is .. && .. where .. is .. && .. is ..,
        y is .. && ..,
        y where .. is .. && .. is ..,
    },
    b where .. is ..,
    c is 0..<,
    c is %% 2 == 0 && %% THREE == 1,
    return is .. && ..
{
    ..
}
```
Notice that refinement patterns for the same value can be separate where statements such as `c is 0..<` and `c is %% 2 == 0 && %% THREE == 1`.  This allows a lot of invariance checking to be at compile time without obtuse type masturbation.

You can also express a transformation in refinement for mutable references with the following pattern `.. -> ..` or `.. -> where .. is ..`.  Some examples:
- `i is %% 2 == 0 -> %% 2 == 1`
- `v where len() is 1..< -> where len() is 0..<`
- `x -> where success() is true`
- `foo is .. ->`

In the case of mutable references, the refinement pattern `i is x` is equivalent to `i is x -> x` and `i where x is y` is equivalent to `i where x is y -> where x is y`.  So to express a refinement transformation such that you cannot determine any compile time information after the function, you would use `i is .. ->` or `i where .. is .. ->` with nothing after the arrow.  These transformations are compile-time checked, making sure every branch mutates the value (or doesn't mutate the value) such that the final result matches the refinement transformation.

There's one last superpower at refinement types disposal.  You can have conditional refinements dependent on other parameters and/or the return value.  Conditional refinements can only appear in the output of a refinement transformation.  So normal references can have refinement transformations but the output must be a conditional refinement.  Given a refinement condition, every branch output is checked and categorized between the refinement condition being true and the refinement condition being false, then the refinement context for all values are combined and matched to each refinement condition category and then checked against the refinement transformation.  For example:

```
fn is_even(x: @s32) = bool where
    x -> if return is true then is %% 2 == 0 else is %% 2 != 0
{
    if x %% 2 == 0 {
        // output path a
        return true;
    }
    // output path b
    return false;
}
```

There are two branches: output path a and b.  We can evaluate the refinement context for each such that a: `x is %% 2 == 0, return is true` and b: `x is %% 2 != 0, return is false`.  To check `if return is true then is %% 2 == 0 else is %% 2 == 1`, we see if every branch that has an output `return is true` has `x is %% 2 == 0` and that every branch that has an output `return is false` has `x is %% 2 != 0`.
