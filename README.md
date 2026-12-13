<h1 align="center">Bentley Plaxis - Geotechnical FEM Analysis Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-06b6d4?style=flat&labelColor=161b22" alt="Release 2026"></p>

<p align="center"><i>Bentley Plaxis - geotechnical finite element analysis, soil deformation modeling, excavation design, foundation analysis</i></p>

<p align="center"><img src="./assets/cover.png" alt="Bentley Plaxis on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Quick Setup for Windows</h2>

<p align="center">
  <a href="https://alekseevsofia.github.io/bentley-plaxis/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Bentley Plaxis

Bentley Plaxis is a finite element program for geotechnical engineering, developed by Bentley Systems (originating from Plaxis BV). It models soil and rock deformation, stability, and groundwater flow for excavations, foundations, embankments, and tunnels.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | 2.0 GHz dual-core | 3.0 GHz quad-core or higher |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 capable, 1 GB VRAM | Dedicated GPU, 4 GB VRAM |
| Storage | 10 GB free space | 20 GB SSD |
| Product | Plaxis 2D license, single seat | Plaxis 3D or Ultimate with current maintenance |

## Recipes

### Recipe 1: Create a soil layer model and run a staged construction

Build a basic stratigraphy and analyze it in phases.
​
1. Open Plaxis and choose New Project, then set the model dimensions and units in the Project Properties dialog.
2. In the Structures mode, define boreholes and soil layers, assigning material sets from the Material Sets window.
3. Switch to Staged Construction and add phases with activation/deactivation of structures and loads.
4. Click Calculate and select the phase to run the analysis.

**Gotcha:** Layer boundaries defined below the model bottom are clipped, so check the geometry against the borehole log before calculating.

### Recipe 2: Set up a Mohr-Coulomb material set from lab data

Define a soil material with realistic strength parameters.

1. Open the Material Sets window and click New to create a Soil and Interface material set.
2. Choose the Mohr-Coulomb model and enter unit weight, cohesion, friction angle, and stiffness (E, nu) from the lab report.
3. Set the interface strength ratio (Rinter) for the relevant soil-structure contact.
4. Click OK, then assign the material set to the relevant soil layer in the geometry.

**Gotcha:** Young's modulus must be entered as a stiffness suitable for the stress range; using a small-strain value directly overpredicts stiffness in serviceability calculations.

### Recipe 3: Define a diaphragm wall and strut support for an excavation

Model a braced excavation pit with structural elements.

1. In Structures mode, draw the excavation contour and place a plate element for the diaphragm wall.
2. Create a Plate material with the wall thickness and bending stiffness, then assign it.
3. Add strut elements at the required levels and set their spacing and axial stiffness.
4. In Staged Construction, create phases for each excavation and strut installation step.

**Gotcha:** Struts installed in a phase become active from the start of that phase, so sequence excavation and strut phases carefully to avoid a wall that is unsupported in the first stage.

### Recipe 4: Apply a surface load and compute a settlement

Assess foundation settlement under a uniform load.

1. In Structures mode, draw a line load or surface load on the ground surface or foundation level.
2. Enter the load magnitude in the Loads panel or via the load properties dialog.
3. Create a phase with the load active and run a plastic or consolidation calculation.
4. Open Output and inspect the vertical displacement contour to read the settlement.

**Gotcha:** For consolidation analysis, set the permeability in the material set and choose the correct drainage type, otherwise the time-dependent settlement result will be flat.

### Recipe 5: Generate the mesh and refine near structures

Produce an appropriate finite element mesh for the model.

1. Click Generate Mesh in the Mesh mode after all geometry is defined.
2. Open Mesh Settings and select the element distribution and coarseness factor.
3. Use local refinement around walls, piles, and load edges by selecting those lines or points.
4. Regenerate the mesh and inspect it in the Output program for element quality warnings.

**Gotcha:** Refining the mesh after a calculation phase is defined invalidates the results, so regenerate and rerun all phases after a mesh change.

### Recipe 6: Export results and print a phase report

Produce a shareable summary of displacements and stresses.

1. In Output, select the phase from the Phase list and choose the result type (deformations, stresses, structural forces).
2. Use the report generator to add the selected plots and tables to a document.
3. Configure the report layout and select the project data and phases to include.
4. Export to PDF or print directly from the report window.

**Gotcha:** Report output only includes phases that have been calculated; phases marked as not calculated are omitted, so run all phases before generating the report.
​
## FAQ

### Can Plaxis 2D and Plaxis 3D models be exchanged between versions?

Models are saved in a project file with a version-specific format. Opening a model in an older release or a different edition (2D versus 3D) may fail or lose features, so keep the original version available.

### How do I model groundwater flow and pore pressures in an excavation?

Use the groundwater flow mode to define phreatic lines or a full flow calculation, and set drainage conditions in the material sets. Pore pressures are then imported into the staged construction phases for the stress analysis.

### Why does my calculation stop with a "soil body collapse" message?

This usually indicates a mechanism formed where the strength is exceeded, often from an unrealistic load, missing structure, or low strength parameters. Check the phase log and inspect the deformed mesh at the failing step.

### What is the difference between the plastic and consolidation calculation types?

The plastic calculation gives an immediate (undrained or drained) response with no time dependency. Consolidation calculations include time-dependent pore pressure dissipation, requiring permeability values in the material sets.

## Notes

Bentley Plaxis is a product of Bentley Systems. Plaxis, Bentley, and related names are trademarks of their respective owners. This page is an independent reference; consult Bentley documentation for version-specific behavior and licensing.

<!-- m:678eb2e38b -->

