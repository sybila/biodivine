# The object model

You opened a model file and you need one thing out of it: the initial concentration of a species, the
value of a parameter, the rate law of a reaction, or the list of everything a compartment holds.
This chapter is the tour of what a model is made of, one kind of object at a time, so that you can
stop at the kind you need. Each stop is a real region of a runnable example, shown in both languages.

## The document this chapter reads

The tour uses one model throughout, small enough to read in a minute and complete enough to have one
of every kind of object in the core language. It is a single enzyme-catalysed reaction, with the
rate constant set by a rule, the product's starting value set by an initial assignment, and one
constraint, one event and one unit definition of its own.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/object_model.rs
:language: rust
:start-after: ANCHOR: document
:end-before: ANCHOR_END: document
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/object_model.py
:language: python
:start-after: ANCHOR: document
:end-before: ANCHOR_END: document
:dedent:
```
:::
::::

The rest of the chapter starts at the part every object shares, and then goes through the kinds in
the order a model uses them. The [reference section](#reference-the-elements-of-the-core-language)
at the end of the chapter lists the elements and the required attributes that the tour does not
reach.

## What every object shares

Every class of the specification inherits from one class, `SBase`, and so every object of a document
answers the same accessors: an identifier, a name, a document-wide `metaid`, an ontology term, the
`notes` and the `annotation`. The class diagram below is the specification's drawing of that base
class; what matters for a reader is the difference between the two identifiers and the fact that the
last two members are opaque.

<!-- diagram: uml-sbase.svg -->
<?xml version="1.0" encoding="UTF-8" standalone="no"?>
<svg
   xmlns:dc="http://purl.org/dc/elements/1.1/"
   xmlns:cc="http://creativecommons.org/ns#"
   xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
   xmlns:svg="http://www.w3.org/2000/svg"
   xmlns="http://www.w3.org/2000/svg"
   xmlns:sodipodi="http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd"
   xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape"
   version="1.1"
   viewBox="43 24 411 232"
   width="411pt"
   height="232pt"
   id="svg2"
   inkscape:version="0.91 r13725"
   sodipodi:docname="sbase-uml.svg">
  <sodipodi:namedview
     pagecolor="#ffffff"
     bordercolor="#666666"
     borderopacity="1"
     objecttolerance="10"
     gridtolerance="10"
     guidetolerance="10"
     inkscape:pageopacity="0"
     inkscape:pageshadow="2"
     inkscape:window-width="1421"
     inkscape:window-height="895"
     id="namedview133"
     showgrid="false"
     inkscape:zoom="1.6956799"
     inkscape:cx="213.01871"
     inkscape:cy="145"
     inkscape:window-x="0"
     inkscape:window-y="0"
     inkscape:window-maximized="0"
     inkscape:current-layer="g41" />
  <metadata
     id="metadata4">
    <dc:date>2014-05-30 18:22Z</dc:date>
    <!-- Produced by OmniGraffle Professional 5.4.4 -->
    <rdf:RDF>
      <cc:Work
         rdf:about="">
        <dc:format>image/svg+xml</dc:format>
        <dc:type
           rdf:resource="http://purl.org/dc/dcmitype/StillImage" />
      </cc:Work>
    </rdf:RDF>
  </metadata>
  <defs
     id="defs6">
    <font-face
       font-family="Helvetica"
       font-size="10"
       units-per-em="1000"
       underline-position="-75.683594"
       underline-thickness="49.316406"
       slope="-1200"
       x-height="539.55078"
       cap-height="719.72656"
       ascent="770.01953"
       descent="-229.98047"
       font-style="italic"
       font-weight="bold"
       id="font-face8">
      <font-face-src
         id="font-face-src10">
        <font-face-name
           name="Helvetica-BoldOblique"
           id="font-face-name12" />
      </font-face-src>
    </font-face>
    <font-face
       font-family="Helvetica"
       font-size="10"
       units-per-em="1000"
       underline-position="-75.683594"
       underline-thickness="49.316406"
       slope="0"
       x-height="522.94922"
       cap-height="717.28516"
       ascent="770.01953"
       descent="-229.98047"
       font-weight="500"
       id="font-face14">
      <font-face-src
         id="font-face-src16">
        <font-face-name
           name="Helvetica"
           id="font-face-name18" />
      </font-face-src>
    </font-face>
    <font-face
       font-family="Helvetica"
       font-size="10"
       units-per-em="1000"
       underline-position="-75.683594"
       underline-thickness="49.316406"
       slope="0"
       x-height="532.22656"
       cap-height="719.72656"
       ascent="770.01953"
       descent="-229.98047"
       font-weight="bold"
       id="font-face20">
      <font-face-src
         id="font-face-src22">
        <font-face-name
           name="Helvetica-Bold"
           id="font-face-name24" />
      </font-face-src>
    </font-face>
    <font-face
       font-family="Helvetica"
       font-size="10"
       units-per-em="1000"
       underline-position="-75.683594"
       underline-thickness="49.316406"
       slope="-1200"
       x-height="522.94922"
       cap-height="717.28516"
       ascent="770.01953"
       descent="-229.98047"
       font-style="italic"
       font-weight="500"
       id="font-face26">
      <font-face-src
         id="font-face-src28">
        <font-face-name
           name="Helvetica-Oblique"
           id="font-face-name30" />
      </font-face-src>
    </font-face>
    <marker
       orient="auto"
       overflow="visible"
       markerUnits="strokeWidth"
       id="FilledDiamond_Marker"
       viewBox="-17 -7 18 14"
       markerWidth="18"
       markerHeight="14"
       color="black">
      <g
         id="g33">
        <path
           d="M -16 0 L -8 6 L 0 0 L -8 -6 Z"
           fill="currentColor"
           stroke="currentColor"
           stroke-width="1"
           id="path35" />
      </g>
    </marker>
  </defs>
  <g
     stroke="none"
     stroke-opacity="1"
     stroke-dasharray="none"
     fill="none"
     fill-opacity="1"
     id="g37">
    <title
       id="title39">Canvas 1</title>
    <g
       id="g41">
      <title
         id="title43">Layer 1</title>
      <rect
         x="46"
         y="26.499996"
         width="177.333"
         height="73.833504"
         fill="white"
         id="rect45" />
      <rect
         x="46"
         y="26.499996"
         width="177.333"
         height="73.833504"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="rect47" />
      <text
         transform="translate(119.167 29.461877)"
         fill="black"
         id="text49"
         style="-inkscape-font-specification:Arial Bold Oblique;font-family:Arial;font-weight:bold;font-style:oblique;font-stretch:normal;font-variant:normal">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-style="italic"
           font-weight="bold"
           x=".21191406"
           y="10"
           textLength="30.576172"
           id="tspan51"
           style="-inkscape-font-specification:Arial Bold Oblique;font-family:Arial;font-weight:bold;font-style:oblique;font-stretch:normal;font-variant:normal">SBase</tspan>
      </text>
      <line
         x1="46.3333"
         y1="44.614783"
         x2="223.333"
         y2="44.614783"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="line53" />
      <text
         transform="translate(51.3333 47.73268)"
         fill="maroon"
         id="text55"
         style="fill:#000000;fill-opacity:1;">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           fill="maroon"
           x="0"
           y="10"
           textLength="110.234375"
           id="tspan57"
           style="fill:#000000;fill-opacity:1;">id: SId  { use=&quot;optional&quot; }</tspan>
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           fill="maroon"
           x="0"
           y="22"
           textLength="136.90918"
           id="tspan59"
           style="fill:#000000;fill-opacity:1;">name: string  { use=&quot;optional&quot; }</tspan>
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           fill="black"
           x="0"
           y="34"
           textLength="127.456055"
           id="tspan61"
           style="fill:#000000;fill-opacity:1;">metaid: ID  { use=&quot;optional&quot; }</tspan>
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           fill="black"
           x="0"
           y="46"
           textLength="22.231445"
           id="tspan63"
           style="fill:#000000;fill-opacity:1;">sboT</tspan>
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           fill="black"
           x="21.123047"
           y="46"
           textLength="50.004883"
           id="tspan65"
           style="fill:#000000;fill-opacity:1;">erm: SBOT</tspan>
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           fill="black"
           x="70.01953"
           y="46"
           textLength="99.106445"
           id="tspan67"
           style="fill:#000000;fill-opacity:1;">erm  { use=&quot;optional&quot; }</tspan>
      </text>
      <rect
         x="192"
         y="121"
         width="259.5"
         height="62.5"
         fill="white"
         id="rect69" />
      <rect
         x="192"
         y="121"
         width="259.5"
         height="62.5"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="rect71" />
      <text
         transform="translate(307.75 124.667)"
         fill="black"
         id="text73"
         style="-inkscape-font-specification:Arial Bold;font-family:Arial;font-weight:bold;font-style:normal;font-stretch:normal;font-variant:normal">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="bold"
           x=".10839844"
           y="10"
           textLength="27.783203"
           id="tspan75"
           style="-inkscape-font-specification:Arial Bold;font-family:Arial;font-weight:bold;font-style:normal;font-stretch:normal;font-variant:normal">Notes</tspan>
      </text>
      <line
         x1="192.166"
         y1="138.833"
         x2="451.333"
         y2="138.833"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="line77" />
      <text
         transform="translate(197.25 142.833)"
         fill="black"
         id="text79">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x="0"
           y="10"
           textLength="118.027344"
           id="tspan81">xmlns: string  { &quot;http://www</tspan>
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x="117.48047"
           y="10"
           textLength="94.155273"
           id="tspan83">.w3.org/1999/xhtml&quot; }</tspan>
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-style="italic"
           font-weight="500"
           x="0"
           y="22"
           textLength="6.118164"
           id="tspan85">{ </tspan>
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-style="italic"
           font-weight="500"
           x="5.571289"
           y="22"
           textLength="236.75293"
           id="tspan87">Almost any well-formed content permitted in XHTML, </tspan>
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-style="italic"
           font-weight="500"
           x="0"
           y="34"
           textLength="170.07812"
           id="tspan89">subject to a few restrictions; see text. }</tspan>
      </text>
      <rect
         x="192"
         y="201"
         width="259.5"
         height="52.3333"
         fill="white"
         id="rect91" />
      <rect
         x="192"
         y="201"
         width="259.5"
         height="52.3333"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="rect93" />
      <text
         transform="translate(295.25 204.667)"
         fill="black"
         id="text95"
         style="-inkscape-font-specification:Arial Bold;font-family:Arial;font-weight:bold;font-style:normal;font-stretch:normal;font-variant:normal">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="bold"
           x=".11816406"
           y="10"
           textLength="52.763672"
           id="tspan97"
           style="-inkscape-font-specification:Arial Bold;font-family:Arial;font-weight:bold;font-style:normal;font-stretch:normal;font-variant:normal">Annotation</tspan>
      </text>
      <line
         x1="192.166"
         y1="218.833"
         x2="451.333"
         y2="218.833"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="line99" />
      <text
         transform="translate(197.25 222.833)"
         fill="black"
         id="text101">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x="0"
           y="10"
           textLength="6.118164"
           id="tspan103">{ </tspan>
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-style="italic"
           font-weight="500"
           x="6.118164"
           y="10"
           textLength="95.029297"
           id="tspan105">Any well-formed XML</tspan>
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-style="italic"
           font-weight="500"
           x="100.78125"
           y="10"
           textLength="146.20117"
           id="tspan107"> content, and with each top-level </tspan>
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-style="italic"
           font-weight="500"
           x="0"
           y="22"
           textLength="145.64941"
           id="tspan109"> element placed in a unique XML</tspan>
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-style="italic"
           font-weight="500"
           x="145.2832"
           y="22"
           textLength="103.950195"
           id="tspan111"> namespace; see text. }</tspan>
      </text>
      <path
         d="M 59.5 108.7085 L 59.5 129.334 L 192 129.334"
         marker-start="url(#FilledDiamond_Marker)"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="path113" />
      <text
         transform="translate(66 115.5)"
         fill="black"
         id="text115">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x="0"
           y="10"
           textLength="24.46289"
           id="tspan117">notes</tspan>
      </text>
      <path
         d="M 192 209.5 L 59.5 209.5 L 59.5 129.334"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="path119" />
      <text
         transform="translate(66 196)"
         fill="black"
         id="text121">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x="0"
           y="10"
           textLength="46.708984"
           id="tspan123">annotation</tspan>
      </text>
      <text
         transform="translate(167.5 115.5)"
         fill="black"
         id="text125">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x=".16015625"
           y="10"
           textLength="16.6796875"
           id="tspan127">0..1</tspan>
      </text>
      <text
         transform="translate(167.5 195)"
         fill="black"
         id="text129">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x=".16015625"
           y="10"
           textLength="16.6796875"
           id="tspan131">0..1</tspan>
      </text>
    </g>
  </g>
</svg>
<!-- /diagram -->

* **`id` is an identifier, unique inside the model.** It is what a reaction writes when it refers to
  a species, and it is what a rule names as its variable. In Rust it is the type `SId`, not a
  string, so a value the specification would refuse cannot travel through the API by accident; in
  Python it is the string the document holds.
* **`metaid` is an identifier for the whole document.** It exists so that a package or an annotation
  can point at an element of any kind, and unlike `id` it does not collide with the identifiers of
  the model.
* **`sboTerm` is a term of the Systems Biology Ontology.** The specification calls SBO terms optional
  annotation, and gives each class its own permitted values; a tool may use one to recognise that a
  species is a protein. The library reads the value and does not interpret it.
* **`notes` is XHTML and `annotation` is arbitrary XML.** The library hands both over as XML
  elements and never rewrites them, which is why a read, edit and write cycle preserves them.

The example reads those members off the model, and shows the one thing about `SId` a Rust user meets
early: the type refuses a string that is not an identifier.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/object_model.rs
:language: rust
:start-after: ANCHOR: sbase
:end-before: ANCHOR_END: sbase
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/object_model.py
:language: python
:start-after: ANCHOR: sbase
:end-before: ANCHOR_END: sbase
:dedent:
```
:::
::::

One property of the library's objects is worth knowing before the tour, because it explains what a
program that holds two of them sees: an object is a **view of an element of the document**, not a
copy of it. Reading through it reads the document, writing through it writes the document, and two
objects for the same element see each other's edits.

Typed lists expose the children that match their item type. Foreign elements remain visible
through the underlying XML element. In Rust, a child slot accepts a detached replacement.
To move a child between slots, clear it from its original slot before setting the destination.

## Compartments, species and parameters

These three are the nouns of a model. A **compartment** is a volume, an area or a point that the
species live in; a **species** is a pool of one substance in one compartment; a **parameter** is a
number the model names so that formulas can refer to it.

Three attributes of a species trip people up, and the example reads all three:

* a species holds a **concentration** or an **amount**, and `hasOnlySubstanceUnits` says which of
  the two the numbers of the model mean;
* `boundaryCondition` says that the species is not changed by the reactions of the model, and
  `constant` says that nothing changes it at all, including rules and events;
* the compartment is named by identifier, so the species does not contain the compartment.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/object_model.rs
:language: rust
:start-after: ANCHOR: participants
:end-before: ANCHOR_END: participants
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/object_model.py
:language: python
:start-after: ANCHOR: participants
:end-before: ANCHOR_END: participants
:dedent:
```
:::
::::

## Reactions and species references

A **reaction** is the one object where the format's indirection becomes visible: it does not hold its
species, it holds *references* to them. A `<speciesReference>` names a species and carries the
stoichiometry, so the same species can be a reactant in one reaction and a product in another, with
different coefficients. A `<modifierSpeciesReference>` names a species that takes part without being
consumed or produced, which is how an enzyme is written.

Reactions also carry a `<kineticLaw>`, which is optional: a model can define the rate of a reaction
by a rule instead, and the specification allows a reaction with no rate at all.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/object_model.rs
:language: rust
:start-after: ANCHOR: reaction
:end-before: ANCHOR_END: reaction
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/object_model.py
:language: python
:start-after: ANCHOR: reaction
:end-before: ANCHOR_END: reaction
:dedent:
```
:::
::::

The class diagram of the reaction is the clearest case of the two ways the specification composes
objects: a reaction *is* an `SBase` (the arrow), and it *has* species references and a kinetic law
(the diamonds).

<!-- diagram: uml-reaction.svg -->
<?xml version="1.0" encoding="UTF-8" standalone="no"?>
<svg
   xmlns:dc="http://purl.org/dc/elements/1.1/"
   xmlns:cc="http://creativecommons.org/ns#"
   xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
   xmlns:svg="http://www.w3.org/2000/svg"
   xmlns="http://www.w3.org/2000/svg"
   xmlns:sodipodi="http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd"
   xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape"
   version="1.1"
   viewBox="42 31 592 578"
   width="592pt"
   height="578pt"
   id="svg2"
   inkscape:version="0.91 r13725"
   sodipodi:docname="reaction-uml.svg">
  <sodipodi:namedview
     pagecolor="#ffffff"
     bordercolor="#666666"
     borderopacity="1"
     objecttolerance="10"
     gridtolerance="10"
     guidetolerance="10"
     inkscape:pageopacity="0"
     inkscape:pageshadow="2"
     inkscape:window-width="1877"
     inkscape:window-height="952"
     id="namedview317"
     showgrid="false"
     inkscape:zoom="1.8477752"
     inkscape:cx="386.19536"
     inkscape:cy="640.49382"
     inkscape:window-x="0"
     inkscape:window-y="0"
     inkscape:window-maximized="0"
     inkscape:current-layer="g51" />
  <metadata
     id="metadata4">
    <dc:date>2014-08-11 04:04Z</dc:date>
    <!-- Produced by OmniGraffle Professional 5.4.4 -->
    <rdf:RDF>
      <cc:Work
         rdf:about="">
        <dc:format>image/svg+xml</dc:format>
        <dc:type
           rdf:resource="http://purl.org/dc/dcmitype/StillImage" />
      </cc:Work>
    </rdf:RDF>
  </metadata>
  <defs
     id="defs6">
    <font-face
       font-family="Helvetica"
       font-size="10"
       units-per-em="1000"
       underline-position="-75.683594"
       underline-thickness="49.316406"
       slope="0"
       x-height="532.22656"
       cap-height="719.72656"
       ascent="770.01953"
       descent="-229.98047"
       font-weight="bold"
       id="font-face8">
      <font-face-src
         id="font-face-src10">
        <font-face-name
           name="Helvetica-Bold"
           id="font-face-name12" />
      </font-face-src>
    </font-face>
    <font-face
       font-family="Helvetica"
       font-size="10"
       units-per-em="1000"
       underline-position="-75.683594"
       underline-thickness="49.316406"
       slope="0"
       x-height="522.94922"
       cap-height="717.28516"
       ascent="770.01953"
       descent="-229.98047"
       font-weight="500"
       id="font-face14">
      <font-face-src
         id="font-face-src16">
        <font-face-name
           name="Helvetica"
           id="font-face-name18" />
      </font-face-src>
    </font-face>
    <font-face
       font-family="Helvetica"
       font-size="10"
       units-per-em="1000"
       underline-position="-75.683594"
       underline-thickness="49.316406"
       slope="-1200"
       x-height="539.55078"
       cap-height="719.72656"
       ascent="770.01953"
       descent="-229.98047"
       font-style="italic"
       font-weight="bold"
       id="font-face20">
      <font-face-src
         id="font-face-src22">
        <font-face-name
           name="Helvetica-BoldOblique"
           id="font-face-name24" />
      </font-face-src>
    </font-face>
    <marker
       orient="auto"
       overflow="visible"
       markerUnits="strokeWidth"
       id="FilledDiamond_Marker"
       viewBox="-17 -7 18 14"
       markerWidth="18"
       markerHeight="14"
       color="black">
      <g
         id="g27">
        <path
           d="M -16 0 L -8 6 L 0 0 L -8 -6 Z"
           fill="currentColor"
           stroke="currentColor"
           stroke-width="1"
           id="path29" />
      </g>
    </marker>
    <font-face
       font-family="Helvetica"
       font-size="10"
       units-per-em="1000"
       underline-position="-75.683594"
       underline-thickness="49.316406"
       slope="-1200"
       x-height="522.94922"
       cap-height="717.28516"
       ascent="770.01953"
       descent="-229.98047"
       font-style="italic"
       font-weight="500"
       id="font-face31">
      <font-face-src
         id="font-face-src33">
        <font-face-name
           name="Helvetica-Oblique"
           id="font-face-name35" />
      </font-face-src>
    </font-face>
    <marker
       orient="auto"
       overflow="visible"
       markerUnits="strokeWidth"
       id="FilledDiamond_Marker_2"
       viewBox="-1 -7 18 14"
       markerWidth="18"
       markerHeight="14"
       color="black">
      <g
         id="g38">
        <path
           d="M 16 0 L 8 -6 L 0 0 L 8 6 Z"
           fill="currentColor"
           stroke="currentColor"
           stroke-width="1"
           id="path40" />
      </g>
    </marker>
    <marker
       orient="auto"
       overflow="visible"
       markerUnits="strokeWidth"
       id="Arrow_Marker"
       viewBox="-17 -7 18 14"
       markerWidth="18"
       markerHeight="14"
       color="black">
      <g
         id="g43">
        <path
           d="M -16 0 L 0 6 L 0 -6 Z"
           fill="none"
           stroke="currentColor"
           stroke-width="1"
           id="path45" />
      </g>
    </marker>
  </defs>
  <g
     stroke="none"
     stroke-opacity="1"
     stroke-dasharray="none"
     fill="none"
     fill-opacity="1"
     id="g47">
    <title
       id="title49">Canvas 1</title>
    <g
       id="g51">
      <title
         id="title53">Layer 1</title>
      <rect
         x="44.967999"
         y="101.58574"
         width="188.39699"
         height="56.046257"
         id="rect57"
         style="stroke:#000000;stroke-width:0.43599868;stroke-linecap:round;stroke-linejoin:round;stroke-opacity:1" />
      <text
         id="text59"
         style="font-style:normal;font-variant:normal;font-weight:bold;font-stretch:normal;font-family:Arial;-inkscape-font-specification:'Arial Bold';fill:#000000"
         x="113.693"
         y="103.65112">
        <tspan
           font-size="10"
           font-weight="bold"
           x="118.90278"
           y="113.65113"
           textLength="42.231445"
           id="tspan61"
           style="font-style:normal;font-variant:normal;font-weight:bold;font-stretch:normal;font-size:10px;font-family:Arial;-inkscape-font-specification:'Arial Bold'">Reaction</tspan>
      </text>
      <line
         x1="45.1073"
         y1="117.69967"
         x2="233.082"
         y2="117.69967"
         id="line63"
         style="stroke:#000000;stroke-width:0.5;stroke-linecap:round;stroke-linejoin:round;stroke-opacity:1" />
      <text
         id="text65"
         style="fill:#000000;fill-opacity:1"
         x="50.333"
         y="119.36557">
        <tspan
           font-size="10"
           font-weight="500"
           x="50.333"
           y="129.36559"
           textLength="111.89453"
           id="tspan67"
           style="font-weight:500;font-size:10px;font-family:Helvetica;fill:#000000;fill-opacity:1">id: SId { use=&quot;required&quot; }</tspan>
      </text>
      <rect
         x="175.833"
         y="417.76367"
         width="110.586"
         height="18"
         fill="white"
         id="rect75" />
      <rect
         x="175.833"
         y="417.76367"
         width="110.586"
         height="18"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="rect77" />
      <text
         transform="translate(194.471 420.76367)"
         fill="black"
         id="text79"
         style="-inkscape-font-specification:Arial Bold;font-family:Arial;font-weight:bold;font-style:normal;font-stretch:normal;font-variant:normal">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="bold"
           x="11.973857"
           y="10"
           textLength="52.788086"
           id="tspan81"
           style="-inkscape-font-specification:Arial Bold;font-family:Arial;font-weight:bold;font-style:normal;font-stretch:normal;font-variant:normal">KineticLaw</tspan>
      </text>
      <rect
         x="312.417"
         y="33.533333"
         width="101.833"
         height="18"
         fill="white"
         id="rect83" />
      <rect
         x="312.417"
         y="33.533333"
         width="101.833"
         height="18"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="rect85" />
      <text
         transform="translate(329.738 36.533333)"
         fill="black"
         id="text87"
         style="-inkscape-font-specification:Arial Bold Oblique;font-family:Arial;font-weight:bold;font-style:oblique;font-stretch:normal;font-variant:normal">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-style="italic"
           font-weight="bold"
           x="19.884664"
           y="10"
           textLength="30.576172"
           id="tspan89"
           style="-inkscape-font-specification:Arial Bold Oblique;font-family:Arial;font-weight:bold;font-style:oblique;font-stretch:normal;font-variant:normal">SBase</tspan>
      </text>
      <rect
         x="340.312"
         y="509.01367"
         width="156.249"
         height="18"
         fill="white"
         id="rect91" />
      <rect
         x="340.312"
         y="509.01367"
         width="156.249"
         height="18"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="rect93" />
      <text
         transform="translate(365.821 512.01367)"
         fill="black"
         id="text95"
         style="-inkscape-font-specification:Arial Bold;font-family:Arial;font-weight:bold;font-style:normal;font-stretch:normal;font-variant:normal">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="bold"
           x=".29334766"
           y="10"
           textLength="109.487305"
           id="tspan97"
           style="-inkscape-font-specification:Arial Bold;font-family:Arial;font-weight:bold;font-style:normal;font-stretch:normal;font-variant:normal">ListOfLocalParameters</tspan>
      </text>
      <text
         transform="translate(202.249 245.042)"
         fill="black"
         id="text99">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x="0"
           y="10"
           textLength="80.043945"
           id="tspan101">speciesReference</tspan>
      </text>
      <text
         transform="translate(79.625 413.17967)"
         fill="black"
         id="text103">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x="0"
           y="10"
           textLength="46.689453"
           id="tspan105">kineticLaw</tspan>
      </text>
      <text
         transform="translate(194.249 440.01367)"
         fill="black"
         id="text107">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x="0"
           y="10"
           textLength="22.231445"
           id="tspan109">math</tspan>
      </text>
      <text
         transform="translate(194.249 504.41367)"
         fill="black"
         id="text111">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x="0"
           y="10"
           textLength="98.36914"
           id="tspan113">listOfLocalParameters</tspan>
      </text>
      <line
         x1="73.967184"
         y1="164.93094"
         x2="73"
         y2="426.5"
         marker-start="url(#FilledDiamond_Marker)"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="line115" />
      <line
         x1="73"
         y1="426.51367"
         x2="175.833"
         y2="426.51367"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="line117" />
      <text
         transform="translate(155.125 413.01367)"
         fill="black"
         id="text119">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x="0"
           y="10"
           textLength="16.6796875"
           id="tspan121">0..1</tspan>
      </text>
      <line
         x1="188"
         y1="444.38867"
         x2="188"
         y2="453.51367"
         marker-start="url(#FilledDiamond_Marker)"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="line123" />
      <line
         x1="188"
         y1="453.51367"
         x2="344.979"
         y2="453.74667"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="line125" />
      <rect
         x="340.312"
         y="444.01367"
         width="259.5"
         height="52.3333"
         fill="white"
         id="rect127" />
      <rect
         x="340.312"
         y="444.01367"
         width="259.5"
         height="52.3333"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="rect129" />
      <text
         transform="translate(458.062 447.68067)"
         fill="black"
         id="text131"
         style="-inkscape-font-specification:Arial Bold;font-family:Arial;font-weight:bold;font-style:normal;font-stretch:normal;font-variant:normal">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="bold"
           x=".33496094"
           y="10"
           textLength="23.330078"
           id="tspan133"
           style="-inkscape-font-specification:Arial Bold;font-family:Arial;font-weight:bold;font-style:normal;font-stretch:normal;font-variant:normal">Math</tspan>
      </text>
      <line
         x1="340.478"
         y1="461.84667"
         x2="599.646"
         y2="461.84667"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="line135" />
      <path
         d="M 340.312 518.01367 L 188 518.01367 L 188 453.51367"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="path147" />
      <text
         transform="translate(426 535.24667)"
         fill="maroon"
         id="text149"
         style="fill:#000000;fill-opacity:1;">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           fill="maroon"
           x=".4951172"
           y="10"
           textLength="15.009766"
           id="tspan151"
           style="fill:#000000;fill-opacity:1;">0..*</tspan>
      </text>
      <text
         transform="translate(350.54 534.99667)"
         fill="black"
         id="text153">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x=".37451172"
           y="10"
           textLength="67.250977"
           id="tspan155">localParameter</tspan>
      </text>
      <text
         transform="translate(318.603 504.41367)"
         fill="black"
         id="text157">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x=".16015625"
           y="10"
           textLength="16.6796875"
           id="tspan159">0..1</tspan>
      </text>
      <rect
         x="176.856"
         y="222.588"
         width="172.625"
         height="18"
         fill="white"
         id="rect161" />
      <rect
         x="176.856"
         y="222.588"
         width="172.625"
         height="18"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="rect163" />
      <text
         transform="translate(204.829 225.588)"
         fill="black"
         id="text165"
         style="-inkscape-font-specification:Arial Bold;font-family:Arial;font-weight:bold;font-style:normal;font-stretch:normal;font-variant:normal">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="bold"
           x=".7093242"
           y="10"
           textLength="120.61035"
           id="tspan167"
           style="-inkscape-font-specification:Arial Bold;font-family:Arial;font-weight:bold;font-style:normal;font-stretch:normal;font-variant:normal">ListOfSpeciesReferences</tspan>
      </text>
      <text
         transform="translate(79.625 172.843)"
         fill="black"
         id="text169">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x=".09863281"
           y="10"
           textLength="67.802734"
           id="tspan171">listOfReactants</tspan>
      </text>
      <text
         transform="translate(79.625 192.105)"
         fill="black"
         id="text173">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x=".37939453"
           y="10"
           textLength="62.24121"
           id="tspan175">listOfProducts</tspan>
      </text>
      <text
         transform="translate(79.625 372.18067)"
         fill="black"
         id="text177">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x=".32763672"
           y="10"
           textLength="49.453125"
           id="tspan179">listOfModifi</tspan>
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x="49.780762"
           y="10"
           textLength="13.8916016"
           id="tspan181">ers</tspan>
      </text>
      <text
         transform="translate(239.446 207.772)"
         fill="black"
         id="text183">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x="0"
           y="10"
           textLength="16.6796875"
           id="tspan185">0..1</tspan>
      </text>
      <text
         transform="translate(185.77 207.772)"
         fill="black"
         id="text187">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x="0"
           y="10"
           textLength="16.6796875"
           id="tspan189">0..1</tspan>
      </text>
      <text
         transform="translate(195.749 344.09067)"
         fill="black"
         id="text191">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x="0"
           y="10"
           textLength="26.674805"
           id="tspan193">modifi</tspan>
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x="26.674805"
           y="10"
           textLength="90.60547"
           id="tspan195">erSpeciesReference</tspan>
      </text>
      <text
         transform="translate(520 301.54)"
         fill="maroon"
         id="text197"
         style="fill:#000000;fill-opacity:1;">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           fill="maroon"
           x=".4951172"
           y="10"
           textLength="15.009766"
           id="tspan199"
           style="fill:#000000;fill-opacity:1;">0..*</tspan>
      </text>
      <path
         d="M 538 356.93967 L 188.542 356.93967 L 188.542 367.06467"
         marker-end="url(#FilledDiamond_Marker_2)"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="path201" />
      <path
         d="M 175.833 384.95567 L 73 385.49667 L 73.145787 387.07284"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="path203" />
      <text
         transform="translate(155.125 372.18067)"
         fill="black"
         id="text205">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x="0"
           y="10"
           textLength="16.6796875"
           id="tspan207">0..1</tspan>
      </text>
      <path
         d="M 273 259.167 L 195.249 259.167 L 195.249 249.417"
         marker-end="url(#FilledDiamond_Marker_2)"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="path209" />
      <text
         transform="translate(255 263.552)"
         fill="maroon"
         id="text211"
         style="fill:#000000;fill-opacity:1;">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           fill="maroon"
           x=".4951172"
           y="10"
           textLength="15.009766"
           id="tspan213"
           style="fill:#000000;fill-opacity:1;">0..*</tspan>
      </text>
      <line
         x1="273"
         y1="259.167"
         x2="273"
         y2="279.938"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="line215" />
      <line
         x1="363.333"
         y1="59.733333"
         x2="363.333"
         y2="68.533333"
         marker-start="url(#Arrow_Marker)"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="line217" />
      <path
         d="m 139.47453,101.5405 0,-29.970128 223.71694,0.651366 0,-8.306986"
         id="path219"
         inkscape:connector-curvature="0"
         style="stroke:#000000;stroke-width:0.78104788;stroke-linecap:round;stroke-linejoin:round" />
      <path
         d="M 363.333 71.933333 L 443.5 71.933333 L 443.5 182.43333"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="path221" />
      <path
         d="M 443.5 71.933333 L 632 71.679333 L 632 385.18067 L 285.667 385.18067 L 400 384.95567"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="path223" />
      <path
         d="M 286.419 426.76367 L 631.667 426.76367 L 632 385.18067"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="path225" />
      <path
         d="M 496.561 518.01367 L 631.667 518.01367 L 631.667 426.76367"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="path227" />
      <rect
         x="175.833"
         y="375.95567"
         width="224.167"
         height="18"
         fill="white"
         id="rect229" />
      <rect
         x="175.833"
         y="375.95567"
         width="224.167"
         height="18"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="rect231" />
      <text
         transform="translate(210.121,378.95567)"
         id="text233"
         style="fill:#000000;-inkscape-font-specification:Arial Bold;font-family:Arial;font-weight:bold;font-style:normal;font-stretch:normal;font-variant:normal">
        <tspan
           font-size="10"
           font-weight="bold"
           x="2.0809648"
           y="10"
           textLength="58.320312"
           id="tspan235"
           style="font-size:10px;font-weight:bold;font-family:Arial;-inkscape-font-specification:Arial Bold;font-style:normal;font-stretch:normal;font-variant:normal">ListOfModifierSpeciesReferences</tspan>
      </text>
      <path
         d="M 205.62683 222.588 L 205.627 206.088 L 73.815338 205.99685"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="path239" />
      <path
         d="M 234.39764 222.588 L 234.397 185.83 L 73.88929 185.99713"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="path241" />
      <line
         x1="443.80692"
         y1="202.06798"
         x2="443.91216"
         y2="259.29627"
         marker-start="url(#Arrow_Marker)"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="line243" />
      <path
         d="M 316.044 279.796 L 316.044 259.245 L 538 259.334 L 538 279.937 L 538 279.937"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="path245" />
      <rect
         x="467.71"
         y="279.937"
         width="141.167"
         height="18"
         fill="white"
         id="rect247" />
      <rect
         x="467.71"
         y="279.937"
         width="141.167"
         height="18"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="rect249" />
      <text
         transform="translate(478.032,282.937)"
         id="text251"
         style="fill:#000000;-inkscape-font-specification:Arial Bold;font-family:Arial;font-weight:bold;font-style:normal;font-stretch:normal;font-variant:normal">
        <tspan
           font-size="10"
           font-weight="bold"
           x="0.48158595"
           y="10"
           textLength="29.433594"
           id="tspan253"
           style="font-size:10px;font-weight:bold;font-family:Arial;-inkscape-font-specification:Arial Bold;font-style:normal;font-stretch:normal;font-variant:normal">ModifierSpeciesReference</tspan>
      </text>
      <rect
         x="199.079"
         y="279.937"
         width="188.333"
         height="47.3966"
         fill="white"
         id="rect257" />
      <rect
         x="199.079"
         y="279.937"
         width="188.333"
         height="47.3966"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="rect259" />
      <text
         transform="translate(250.912 282.062)"
         fill="black"
         id="text261"
         style="-inkscape-font-specification:Arial Bold;font-family:Arial;font-weight:bold;font-style:normal;font-stretch:normal;font-variant:normal">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="bold"
           x=".41894531"
           y="10"
           textLength="86.16211"
           id="tspan263"
           style="-inkscape-font-specification:Arial Bold;font-family:Arial;font-weight:bold;font-style:normal;font-stretch:normal;font-variant:normal">SpeciesReference</tspan>
      </text>
      <line
         x1="199.245"
         y1="297.77"
         x2="387.248"
         y2="297.77"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="line265" />
      <text
         transform="translate(203.333 299.333)"
         fill="black"
         id="text267">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x="0"
           y="10"
           textLength="179.15527"
           id="tspan269">stoichiometry: double  { use=&quot;optional&quot;  }</tspan>
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           x="0"
           y="22"
           textLength="78.950195"
           id="tspan271">constant: boolean</tspan>
      </text>
      <rect
         x="369.832"
         y="154.15167"
         width="148.416"
         height="39.181667"
         fill="white"
         id="rect273" />
      <rect
         x="369.832"
         y="154.15167"
         width="148.416"
         height="39.181667"
         stroke="maroon"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="rect275"
         style="stroke:#000000;stroke-opacity:1" />
      <text
         transform="translate(384.54 156.98467)"
         fill="black"
         id="text277"
         style="-inkscape-font-specification:Arial Bold Oblique;font-family:Arial;font-weight:bold;font-style:oblique;font-stretch:normal;font-variant:normal">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-style="italic"
           font-weight="bold"
           x=".024902344"
           y="10"
           textLength="118.950195"
           id="tspan279"
           style="-inkscape-font-specification:Arial Bold Oblique;font-family:Arial;font-weight:bold;font-style:oblique;font-stretch:normal;font-variant:normal">SimpleSpeciesReference</tspan>
      </text>
      <line
         x1="369.998"
         y1="171.98467"
         x2="518.414"
         y2="171.98467"
         stroke="maroon"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="line281"
         style="stroke:#000000;stroke-opacity:1" />
      <text
         transform="translate(375.165 175.98467)"
         fill="maroon"
         id="text283"
         style="fill:#000000;fill-opacity:1">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           fill="maroon"
           x="0"
           y="10"
           textLength="70.03418"
           id="tspan285"
           style="fill:#000000;fill-opacity:1">species: SIdRef</tspan>
      </text>
      <line
         x1="320.71017"
         y1="222.588"
         x2="320.49988"
         y2="71.882354"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="line287" />
      <line
         x1="538.25"
         y1="356.99667"
         x2="538.28775"
         y2="297.937"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="line289" />
      <rect
         x="444.188"
         y="540.51367"
         width="177.145"
         height="65.899002"
         fill="white"
         id="rect291" />
      <rect
         x="444.188"
         y="540.51367"
         width="177.145"
         height="65.899002"
         stroke="maroon"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="rect293"
         style="stroke:#000000;stroke-opacity:1" />
      <text
         transform="translate(490.226 543.51367)"
         fill="black"
         id="text295"
         style="-inkscape-font-specification:Arial Bold;font-family:Arial;font-weight:bold;font-style:normal;font-stretch:normal;font-variant:normal">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="bold"
           x="5.0151187"
           y="10"
           textLength="75.039062"
           id="tspan297"
           style="-inkscape-font-specification:Arial Bold;font-family:Arial;font-weight:bold;font-style:normal;font-stretch:normal;font-variant:normal">LocalParameter</tspan>
      </text>
      <text
         transform="translate(448.76 563.74567)"
         fill="maroon"
         id="text299"
         style="fill:#000000;fill-opacity:1">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           fill="maroon"
           x="0"
           y="10"
           textLength="111.89453"
           id="tspan301"
           style="fill:#000000;fill-opacity:1">id: SId  { use=&quot;required&quot; }</tspan>
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           fill="maroon"
           x="0"
           y="22"
           textLength="146.93359"
           id="tspan303"
           style="fill:#000000;fill-opacity:1">value: double  {  use=&quot;optional&quot;  }</tspan>
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           fill="maroon"
           x="0"
           y="34"
           textLength="165.25391"
           id="tspan305"
           style="fill:#000000;fill-opacity:1">units:  UnitSIdRef  {  use=&quot;optional&quot;  }</tspan>
      </text>
      <path
         d="M 444 559.74667 L 621.333 559.74667 L 621.333 560.41267"
         stroke="maroon"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="path307"
         style="stroke:#000000;stroke-opacity:1" />
      <path
         d="M 444 549.24867 L 346.494 549.24867 L 346.494 535.66567"
         marker-end="url(#FilledDiamond_Marker_2)"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="path309" />
      <path
         d="M 631.667 518.01367 L 631.667 568.836 L 621.333 568.836"
         stroke="black"
         stroke-linecap="round"
         stroke-linejoin="round"
         stroke-width=".5"
         id="path311" />
      <text
         transform="translate(318.83333 439.746)"
         fill="maroon"
         id="text313"
         style="fill:#000000;fill-opacity:1;">
        <tspan
           font-family="Helvetica"
           font-size="10"
           font-weight="500"
           fill="maroon"
           x=".16015625"
           y="10"
           textLength="16.6796875"
           id="tspan315"
           style="fill:#000000;fill-opacity:1;">0..1</tspan>
      </text>
      <text
         y="131.05658"
         x="49.813171"
         id="text65-5"
         style="font-size:12px;fill:#000000;fill-opacity:1">
        <tspan
           font-size="10"
           font-weight="500"
           x="49.813171"
           y="141.05663"
           textLength="111.89453"
           id="tspan67-2"
           style="font-weight:500;font-size:10px;font-family:Helvetica;fill:#000000;fill-opacity:1">reversible: boolean</tspan>
      </text>
      <text
         y="130.00406"
         x="49.937862"
         id="text65-5-2"
         style="font-size:12px;fill:#000000;fill-opacity:1">
        <tspan
           font-size="10"
           font-weight="500"
           x="49.937862"
           y="152.00406"
           textLength="87.27539"
           id="tspan69-3-9"
           style="font-weight:500;font-size:10px;font-family:Helvetica;fill:#000000;fill-opacity:1">compartment: SIdRef { use=&quot;optional&quot; }</tspan>
      </text>
      <text
         y="464.81058"
         x="347.19012"
         id="text49"
         style="font-size:12px;fill:#000000;fill-opacity:1;stroke:none;stroke-dasharray:none;stroke-opacity:1">
        <tspan
           font-size="10"
           font-weight="500"
           x="347.19012"
           y="474.81058"
           textLength="118.027344"
           id="tspan51"
           style="font-weight:500;font-size:10px;font-family:Helvetica">xmlns: string { &quot;http://www.w3.org/1998/Math/MathML&quot; }</tspan>
        <tspan
           font-size="10"
           font-style="italic"
           font-weight="500"
           x="347.19012"
           y="486.81058"
           textLength="42.24121"
           id="tspan55"
           style="font-style:italic;font-weight:500;font-size:10px;font-family:Helvetica" />
      </text>
      <text
         style="font-size:11.96059799px;fill:#000000;fill-opacity:1;stroke:none;stroke-dasharray:none;stroke-opacity:1"
         id="text3485"
         transform="scale(0.99671651,1.0032943)"
         x="349.15201"
         y="462.47211">
        <tspan
           style="font-style:italic;font-weight:500;font-size:9.96716404px;font-family:Helvetica"
           id="tspan3491"
           textLength="42.24121"
           y="484.39987"
           x="349.15201"
           font-weight="500"
           font-style="italic"
           font-size="10">{ MathML content evaluating to a numerical value. }</tspan>
      </text>
    </g>
  </g>
</svg>
<!-- /diagram -->

## Rules

A **rule** states an equation that holds at every instant of a simulation, and the three kinds say
how. An **assignment rule** replaces a value: whenever the value is needed, the formula is evaluated
instead. A **rate rule** gives the derivative of a variable. An **algebraic rule** gives a relation
with no designated left-hand side, which is what a conserved quantity or a steady-state assumption
is written as.

A symbol that a rule assigns must not also be assigned elsewhere: a parameter with an assignment
rule must not be `constant`, and a species with a rate rule must not be a boundary condition. The
specification states that requirement in its appendix on model consistency rather than among its
validation rules, and this library does not report it: a constant parameter that is also the target
of an assignment rule validates with no issues. [Known limitations](limitations.md) records the gap.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/object_model.rs
:language: rust
:start-after: ANCHOR: rules
:end-before: ANCHOR_END: rules
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/object_model.py
:language: python
:start-after: ANCHOR: rules
:end-before: ANCHOR_END: rules
:dedent:
```
:::
::::

## Initial assignments

A rule is a statement about a simulation; an **initial assignment** is a statement about time zero.
It sets the starting value of a symbol by a formula, which is what a value that depends on the rest
of the model needs and a literal attribute cannot express.

The difference between an initial assignment and an assignment rule is worth remembering, because
they look identical in a file: an initial assignment is evaluated once, before the simulation
starts, and an assignment rule holds during the whole of it.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/object_model.rs
:language: rust
:start-after: ANCHOR: initial_assignments
:end-before: ANCHOR_END: initial_assignments
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/object_model.py
:language: python
:start-after: ANCHOR: initial_assignments
:end-before: ANCHOR_END: initial_assignments
:dedent:
```
:::
::::

## Events

An **event** watches a condition and, when the condition becomes true, assigns new values after an
optional delay. Its parts are worth reading in order:

* the **trigger** is a formula that becomes true at the moment the event fires. Its two attributes
  say what the trigger is before the simulation starts (`initialValue`) and whether a condition that
  stops being true again cancels the event (`persistent`);
* the **delay** is a formula giving the time between the trigger and the assignments, and it is
  optional;
* the **event assignments** are the values the event writes, one per symbol.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/object_model.rs
:language: rust
:start-after: ANCHOR: events
:end-before: ANCHOR_END: events
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/object_model.py
:language: python
:start-after: ANCHOR: events
:end-before: ANCHOR_END: events
:dedent:
```
:::
::::

## Constraints

A **constraint** is a statement the model makes about itself: a formula that must not be false
during a simulation. The library reads it like any other formula and does not enforce it: a
constraint whose formula is literally false reports nothing. What the library does report about a
constraint is whether the formula is legal, not whether it holds, so a constraint is a promise to the
program that runs the model rather than a check the library performs.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/object_model.rs
:language: rust
:start-after: ANCHOR: constraints
:end-before: ANCHOR_END: constraints
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/object_model.py
:language: python
:start-after: ANCHOR: constraints
:end-before: ANCHOR_END: constraints
:dedent:
```
:::
::::

## Units

A **unit definition** names a combination of the built-in units, and the model refers to it by
identifier wherever a value carries units: the rate constant of the example is in `per_second`, and
the definition says what that means. A unit has four attributes, and in the core language all four
are written out.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/object_model.rs
:language: rust
:start-after: ANCHOR: units
:end-before: ANCHOR_END: units
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/object_model.py
:language: python
:start-after: ANCHOR: units
:end-before: ANCHOR_END: units
:dedent:
```
:::
::::

## Reference: the elements of the core language

The tour above leaves out the kinds a model uses less often and the attributes whose meaning you can
look up when you meet them. This section is that lookup table, not a reading sequence: it lists every
element of the core language the library types, where it lives, and which of its attributes the
specification requires. The rows are the core rows of the library's own attribute table
(`src/constants/element.rs`).

| element | held by | required attributes |
| --- | --- | --- |
| `sbml` | nothing (the root) | `level`, `version` |
| `model` | `sbml` | none in the core |
| `functionDefinition` | `listOfFunctionDefinitions` | `id` |
| `unitDefinition` | `listOfUnitDefinitions` | `id` |
| `unit` | `listOfUnits` | `kind`, `exponent`, `scale`, `multiplier` |
| `compartment` | `listOfCompartments` | `id`, `constant` |
| `species` | `listOfSpecies` | `id`, `compartment`, `hasOnlySubstanceUnits`, `boundaryCondition`, `constant` |
| `parameter` | `listOfParameters` | `id`, `constant` |
| `initialAssignment` | `listOfInitialAssignments` | `symbol` |
| `algebraicRule` | `listOfRules` | none |
| `assignmentRule` | `listOfRules` | `variable` |
| `rateRule` | `listOfRules` | `variable` |
| `constraint` | `listOfConstraints` | none |
| `reaction` | `listOfReactions` | `id`, `reversible` |
| `speciesReference` | `listOfReactants`, `listOfProducts` | `species`, `constant` |
| `modifierSpeciesReference` | `listOfModifiers` | `species` |
| `kineticLaw` | `reaction` | none |
| `localParameter` | `listOfLocalParameters` | `id` |
| `event` | `listOfEvents` | `useValuesFromTriggerTime` |
| `trigger` | `event` | `initialValue`, `persistent` |
| `priority` | `event` | none |
| `delay` | `event` | none |
| `eventAssignment` | `listOfEventAssignments` | `variable` |

The attributes and children the tour does not use, one line each:

* **`functionDefinition`** gives a name to a formula, and the formula is used through a `csymbol`
  that refers to it; a model that writes its rate laws once and uses them twice has one.
* **`localParameter`** is a parameter that exists only inside the kinetic law it belongs to, which
  is how a rate constant is kept out of the model's namespace.
* **`priority`** orders the events that fire at the same instant, and is meaningful only for a
  program that reads it.
* **`conversionFactor`** on a model or a species converts between the units of amount and the units
  of extent when a reaction's rate is computed, and it is the Level 3 replacement for a conversion
  the older levels expressed differently.
* **`units`** on a parameter, a species or a compartment names the unit definition its value is in,
  and **`substanceUnits`**, **`volumeUnits`**, **`areaUnits`**, **`lengthUnits`**, **`timeUnits`**
  and **`extentUnits`** on the model name the defaults.
* **`notes` and `annotation`** are the two children every object may carry. They are kept as XML
  ([What SBML is](what-is-sbml.md) introduces them), and the library does not interpret them.
  For a qualitative model, the [SBML-qual chapter](../io-logical/sbml-qual.md) of the Logical
  models part reads the BioModels qualifiers and the notes into a structured form.

Everything else in a real document belongs to a package: a `comp:submodel`, an `fbc:objective` or a
`qual:transition` is not part of the core language. The next chapters are about those:
[Levels, versions and packages](levels-versions-and-packages.md) explains how a document declares
them, and the chapter after it shows one use case per package.

## What you can do now

* Reach any object of a core document by kind, and read its values with the types the specification
  gives them.
* Tell an identifier from a `metaid`, and say what `SBase` adds to every object.
* Read a reaction the way the format writes it: references to species, and a kinetic law or a rule.
* Look up the elements and required attributes the tour skipped.

Where to go next: [Formulas](formulas.md) is the chapter about the `<math>` children this chapter
kept pointing at, and [Validating a document](validation.md) is the chapter about the rule the tour
mentions twice.

The class descriptions and the two class diagrams of this chapter are adapted from the SBML
specification; see [Where this text comes from](index.md#where-this-text-comes-from).
