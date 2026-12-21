"""Book chapter "SBML-qual": the traps of the format — what an identifier of an input
means, the effects that are refused, and the overlapping terms.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

from biodivine import io_logical, sbml
from biodivine.io_logical import ConversionError

SHELL = """<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
      xmlns:qual="http://www.sbml.org/sbml/level3/version1/qual/version1"
      qual:required="true">
  <model>
    <listOfCompartments><compartment id="cell" constant="true"/></listOfCompartments>
    <qual:listOfQualitativeSpecies>
      <qual:qualitativeSpecies qual:id="target" qual:compartment="cell"
                               qual:maxLevel="2" qual:constant="false"/>
      <qual:qualitativeSpecies qual:id="signal" qual:compartment="cell"
                               qual:maxLevel="1" qual:constant="false"/>
    </qual:listOfQualitativeSpecies>
    <qual:listOfTransitions>
      {transition}
    </qual:listOfTransitions>
  </model>
</sbml>
"""


def formula(name, level):
    """The MathML formula that compares the identifier `name` with the number `level`."""
    return (
        '<math xmlns="http://www.w3.org/1998/Math/MathML">'
        f"<apply><eq/><ci>{name}</ci>"
        f'<cn type="integer">{level}</cn></apply></math>'
    )


# ANCHOR: threshold_level
# The identifier of a qualitative species represents its level — but the identifier
# of an *input* represents its `thresholdLevel`, and the identifier of an output its
# `outputLevel`: both are the constants of the transition the formula belongs to. A
# `<ci>` that names the input `in_signal` compares its threshold, 1, and not the
# level of `signal`.
document = sbml.reads(SHELL.format(transition="""
    <qual:transition>
      <qual:listOfInputs>
        <qual:input qual:id="in_signal" qual:qualitativeSpecies="signal"
                    qual:thresholdLevel="1" qual:transitionEffect="none"/>
      </qual:listOfInputs>
      <qual:listOfOutputs>
        <qual:output qual:qualitativeSpecies="target"
                     qual:transitionEffect="assignmentLevel"/>
      </qual:listOfOutputs>
      <qual:listOfFunctionTerms>
        <qual:defaultTerm qual:resultLevel="0"/>
        <qual:functionTerm qual:resultLevel="1">
          {first}
        </qual:functionTerm>
        <qual:functionTerm qual:resultLevel="2">
          {second}
        </qual:functionTerm>
      </qual:listOfFunctionTerms>
    </qual:transition>
""".format(first=formula("in_signal", 1), second=formula("in_signal", 2))))
target = io_logical.sbml.to_logical(document).value.find_variable("target")
terms = target.update_function.terms
# The threshold is 1: the first comparison holds in every state, the second never —
# and a comparison of two such constants evaluates at once.
assert terms[0].condition.kind == "true"
assert terms[1].condition.kind == "false"
# ANCHOR_END: threshold_level

# ANCHOR: refused_effects
# The input effect `consumption` and the output effect `production` change levels
# outside the term structure the common model holds — a consumption consumes the
# species in every transition, not only where a term applies — so a document with
# either is refused, with its own code.
try:
    io_logical.sbml.to_logical(
        sbml.reads(
            SHELL.format(
                transition="""
    <qual:transition>
      <qual:listOfInputs>
        <qual:input qual:qualitativeSpecies="signal"
                    qual:transitionEffect="consumption"/>
      </qual:listOfInputs>
      <qual:listOfOutputs>
        <qual:output qual:qualitativeSpecies="target"
                     qual:transitionEffect="assignmentLevel"/>
      </qual:listOfOutputs>
      <qual:listOfFunctionTerms>
        <qual:defaultTerm qual:resultLevel="0"/>
      </qual:listOfFunctionTerms>
    </qual:transition>
"""
            )
        )
    )
    raise AssertionError("the effect is refused")
except ConversionError as error:
    codes = [entry.code for entry in error.entries]
    assert "consumption-effect" in codes, f"got {codes}"

try:
    io_logical.sbml.to_logical(
        sbml.reads(
            SHELL.format(
                transition="""
    <qual:transition>
      <qual:listOfInputs>
        <qual:input qual:qualitativeSpecies="signal"
                    qual:transitionEffect="none"/>
      </qual:listOfInputs>
      <qual:listOfOutputs>
        <qual:output qual:qualitativeSpecies="target"
                     qual:transitionEffect="production"/>
      </qual:listOfOutputs>
      <qual:listOfFunctionTerms>
        <qual:defaultTerm qual:resultLevel="0"/>
      </qual:listOfFunctionTerms>
    </qual:transition>
"""
            )
        )
    )
    raise AssertionError("the effect is refused")
except ConversionError as error:
    codes = [entry.code for entry in error.entries]
    assert "production-effect" in codes, f"got {codes}"
# ANCHOR_END: refused_effects

# ANCHOR: disjoint_export
# Two function terms that can hold together while selecting different levels
# conflict: the specification requires equal levels whenever several terms hold,
# and the conversion reports `conflicting-terms` — the document order stays, and
# the first matching term wins. On the way out, the export makes the terms
# **disjoint**: each condition is conjoined with the negation of the earlier ones
# it can hold with, which preserves the level every state selects.
document = sbml.reads(
    SHELL.format(
        transition="""
    <qual:transition>
      <qual:listOfInputs>
        <qual:input qual:qualitativeSpecies="signal"
                    qual:transitionEffect="none"/>
      </qual:listOfInputs>
      <qual:listOfOutputs>
        <qual:output qual:qualitativeSpecies="target"
                     qual:transitionEffect="assignmentLevel"/>
      </qual:listOfOutputs>
      <qual:listOfFunctionTerms>
        <qual:defaultTerm qual:resultLevel="0"/>
        <qual:functionTerm qual:resultLevel="2">
          {first}
        </qual:functionTerm>
        <qual:functionTerm qual:resultLevel="1">
          {second}
        </qual:functionTerm>
      </qual:listOfFunctionTerms>
    </qual:transition>
""".format(first=formula("signal", 0), second=formula("signal", 0))
    )
)
conversion = io_logical.sbml.to_logical(document)
codes = [entry.code for entry in conversion.report]
assert "conflicting-terms" in codes, "the report names the conflict"

# The export disjoints the two terms: the second is written with the negation of
# the first conjoined, and reads back with the same levels in the same order.
text = io_logical.sbml.from_logical(conversion.value).value.to_string()
assert "<not/>" in text, "the negation is conjoined in"
target = io_logical.sbml.to_logical(sbml.reads(text)).value.find_variable("target")
assert [term.level for term in target.update_function.terms] == [2, 1]
# ANCHOR_END: disjoint_export

print("the thresholds resolve, the effects are refused, the terms disjoint")