<script setup>
import BeamCalculator from './BeamCalculator.vue'
</script>

# Examples

## Simply supported steel beam

Choose a synthetic S235 I-section with full lateral restraint. The larger section scales
all dimensions by 1.5. Enter the total factored uniform load including self-weight.
For load w and span L, the support shear is wL/2 and the midspan moment is wL²/8.
Between them the calculator samples both halves of the span at L/20 intervals.
Each row shows the highest sampled utilisation for that check across all stations.

<BeamCalculator />

These are illustrative section properties. Check deflection, connections and restraint separately.

## Worked examples

<!--@include: ../README.md#worked-->

<!--@include: ../README.md#sources-->
