# DoubleThink interpreter

## Running the program

`cargo run --bin new_speak -- example.txt`

## Variable declaration and variable reassignment

- `var name = "Gill"`
- `var last;`
- `var last = "Osborne";`

## Types

- `var num = 1;`
- `var str = "Literal";`
- `var bool_1 = truth;`
- `var bool_2 = thoughtCrime;`
- `var empty = nil;`

## Printing

```typescript
redact "this will print";
```

## Function declaration and usage

```typescript
func taco() {
  return "tuesday"
}

taco();
```

## Control flow

```typescript
var i = 0;

on (i < 10) {
    redact i;
    i = i + 1;
} otherwise {
  redact "On the other hand";
}
```

## Loops

```typescript
while (truth) {
  redact "infinite";
}

for (var i = 0; i < 100; i = i + 1) {
  redact "Cheese";

  on (i == 5) {
    break;
    
  }
}
```

## Ministries and objects

```typescript
ministry Love {
  func whoami() {
    redact "Ministry of Love";
  }

  func init(num_1, num_2) {
    this.num_1 = num_1;
    this.num_1 = num_1;
  }

  func add() {
    return this.num_1 + this.num_2;
  }
}

var miniluv = Love(2, 2);
miniluv.whoami();
miniluv.add();
```

## Deleting properties

```typescript
ministry Plenty {
  func init(name) {
    this.name = name;
  }
}

var miniplent = Plenty("miniplent");
miniplent.name = nil;

```

## Standard library functions

```typescript
var time_1 = time();

// Do work here
var str = "I'm a string";
redact type(str);
var time_2 = time();

redact time_2 - time_1;
```
