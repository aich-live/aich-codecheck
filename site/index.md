<script setup>
import Floor from './Floor.vue'
</script>

# aich-codecheck

Check steel, concrete and timber members and find the governing Eurocode clause.

[Steel beam](./examples.md) · [Guide](./guide.md) · [API](./api.md) · [Validation](./validation.md) ·
[Changelog](./changelog.md)

Change the floor span, load or section depth. Select a joist (J) or girder (G) to inspect its checks.

<Floor />

<details>
<summary>Floor geometry, loads and restraints</summary>

The plan shows two bays of simply supported C24 joists at 600 mm centres.
Each joist is 100 mm wide with lateral restraint at midspan. The load is the total uniform
design pressure including self-weight. Edge joists carry half the width of interior joists.
The example uses service class 1 and medium load duration.

Each restrained S235 I-girder spans 6 m between simple supports. The middle girder carries
joist reactions from both bays. The section control scales all girder dimensions together
from a 200 mm deep reference section and changes the joist depth at constant width.

Joist stations start at zero and advance by a tenth of the span. Girder stations start
at the left support and include both sides of each interior point load.
The plan is schematic. Check deflection, connections and restraint separately.

</details>

## Why use it

<!--@include: ../README.md#why-->

## Performance

<!--@include: ../README.md#performance-->

## Install

<!--@include: ../README.md#install-->

## Timber bending

<!--@include: ../README.md#quick-->
