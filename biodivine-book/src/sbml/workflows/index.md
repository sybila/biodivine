# The workflows

These five chapters are tasks rather than topics. Each one starts from a document you did not write
and ends with something you can do with it: a summary of what is in it, an edit you saved, a repair,
or a reading of a model that is not kinetics.

| # | workflow | you have | you want |
| --- | --- | --- | --- |
| 8.1 | [Inspecting a model](inspect-a-model.md) | a file somebody sent you | to know what is in it, and whether it is sound |
| 8.2 | [Changing a value and saving it](change-and-save.md) | a value that is wrong | the file changed, and nothing else lost |
| 8.3 | [Checking and repairing](check-and-repair.md) | a file a tool refused | the violation found and fixed |
| 8.4 | [Reading a qualitative model](qualitative-model.md) | a Boolean or logical model | the network it describes |
| 8.5 | [Reading a constraint-based model](constraint-based-model.md) | a metabolic model | its bounds, its objective and its genes |

What all five assume is the same: you can read a document and reach an object in it
([What SBML is](../what-is-sbml.md) and [The object model](../the-object-model.md) are the two
chapters that teach that), and you know that a document of any level the library knows gives you a
model ([Levels, versions and packages](../levels-versions-and-packages.md)). Every workflow says in
its first lines what else it assumes.

The documents the workflows read are real ones from the library's own test inputs, named at the point
where each is read, with the provenance of every file in
`biodivine-lib-sbml/test-inputs/README.md`. Nothing here writes to them: the one workflow that saves
writes to a temporary file.

```{toctree}
:maxdepth: 1
:hidden:
inspect-a-model
change-and-save
check-and-repair
qualitative-model
constraint-based-model
```
