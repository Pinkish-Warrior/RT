     1→## PROJECTFLOW
     2→
     3→```mermaid
     4→graph TD
     5→    A[Phase 1: Foundation & Infrastructure] --> B[Phase 2: Basic Ray-Object Intersection]
     6→    B --> C[Phase 3: Lighting & Shading]
     7→    C --> D[Phase 4: Scene Management & Camera Control]
     8→    D --> E[Phase 5: Optimization & Performance]
     9→    E --> F[Phase 6: Bonus Features - Optional]
    10→    E --> G[Phase 7: Required Demo Images]
    11→    F --> G
    12→    G --> H[Phase 8: Documentation & Polish]
    13→```
    14→
    15→## Project Workflow: RT Ray Tracer
    16→
    17→This document outlines the detailed workflow for the RT Ray Tracer project, aligning with the requirements in `CREATEME.md` and ensuring all acceptance criteria in `AUDITME.md` (including bonus features) are met.
    18→
    19→### Phase 1: Foundation & Infrastructure
    20→*   **Objective:** Establish the core Rust project environment and fundamental utilities for 3D mathematics and image output.
    21→*   **Tasks:**
    22→    *   Set up a new Rust project (`Cargo`).
    23→    *   Implement `Vector` and `Point` types for 3D mathematics, including essential operations (dot, cross product, normalization) and transformations.
    24→    *   Develop a `PPM` file writer to generate image output, handling header creation (P3 format, resolution, color depth) and pixel data.
    25→    *   Define a basic `Ray` structure and implement initial ray generation from a camera.
    26→    *   Build a rudimentary camera system capable of defining its position, orientation, and casting rays through pixels.
    27→    *   Set up command-line argument parsing for basic configuration (e.g., initial scene selection, output resolution).
    28→*   **`AUDITME.md` Criteria Addressed:** Implicitly foundational for all functional requirements.
    29→
    30→### Phase 2: Basic Ray-Object Intersection
    31→*   **Objective:** Implement accurate geometric intersection detection for all required 3D object types.
    32→*   **Tasks:**
    33→    *   Implement ray-sphere intersection, returning hit point and surface normal.
    34→    *   Implement ray-plane intersection, handling arbitrary orientations.
    35→    *   Implement ray-cube (or AABB) intersection, with correct normal calculation for each face.
    36→    *   Implement ray-cylinder intersection, including caps.
    37→    *   Create a generic intersection data structure to hold hit point, surface normal, and object reference.
    38→*   **`AUDITME.md` Criteria Addressed:** Enables rendering of "at least one of each object" (sphere, plane, cube, cylinder) for demo images.
    39→
    40→### Phase 3: Lighting & Shading
    41→*   **Objective:** Integrate realistic lighting, diffuse shading, and shadow casting into the rendering pipeline.
    42→*   **Tasks:**
    43→    *   Implement scene light sources (e.g., point lights) with configurable position and intensity.
    44→    *   Accurately calculate surface normals for all implemented object types at the intersection point.
    45→    *   Develop diffuse shading (Lambertian model) to color pixels based on the angle between the surface normal and light direction.
    46→    *   Implement shadow casting: for each shaded point, trace a ray towards the light source to determine if it's occluded by another object.
    47→    *   Add basic ambient lighting to prevent completely black unlit areas.
    48→    *   Develop a simple material/color system to assign colors and diffuse reflection properties to objects.
    49→*   **`AUDITME.md` Criteria Addressed:** "Considering all of the previous pictures, can you see shadows from the objects?"
    50→
    51→### Phase 4: Scene Management & Camera Control
    52→*   **Objective:** Provide robust systems for defining and manipulating 3D scenes, and flexible camera positioning.
    53→*   **Tasks:**
    54→    *   Design a `Scene` structure to contain objects, light sources, and background color.
    55→    *   Implement functionalities to translate, rotate, and potentially scale objects within the scene (`CREATEME.md`: "change an object's location").
    56→    *   Develop a comprehensive camera control system:
    57→        *   Set camera position at arbitrary points.
    58→        *   Define camera look-at direction or orientation.
    59→        *   Adjust field of view.
    60→    *   Implement configurable output resolution (`CREATEME.md`: "changing the output image's resolution easily") via command-line arguments or configuration file.
    61→*   **`AUDITME.md` Criteria Addressed:**
    62→    *   "Is it possible to reduce the resolution of the output image?"
    63→    *   "Move the camera and render the same scene. Does the image correspond to the same scene, but from a different perspective?"
    64→
    65→### Phase 5: Optimization & Performance
    66→*   **Objective:** Ensure reasonable rendering performance and scalability for different resolutions.
    67→*   **Tasks:**
    68→    *   Profile the ray tracing core to identify and optimize performance bottlenecks.
    69→    *   Minimize redundant calculations, especially in ray intersection loops.
    70→    *   Investigate and, if feasible, implement spatial data structures (e.g., Bounding Volume Hierarchies - BVHs) to accelerate intersection tests.
    71→    *   Consider implementing multi-threading to parallelize rendering across CPU cores (e.g., dividing the image into tiles).
    72→    *   Add optional progress reporting during lengthy renders.
    73→*   **`AUDITME.md` Criteria Addressed:** Implicitly ensures that the rendering process is efficient enough for practical use, complementing configurable resolution.
    74→
    75→### Phase 6: Bonus Features (Optional)
    76→*   **Objective:** Implement advanced visual effects as optional enhancements, controllable by command-line flags.
    77→*   **Tasks:**
    78→    *   **Reflection:** Implement calculation of reflected rays and recursive ray tracing for reflective surfaces. Add a reflectivity material property and a command-line flag (e.g., `-r`) to enable/disable.
    79→    *   **Refraction:** Implement Snell's law for refracted rays, handling transparent objects. Add transparency and refractive index material properties and a command-line flag (e.g., `-f`) to enable/disable.
    80→    *   **Textures:** Implement texture mapping onto object surfaces. Add texture properties to materials and a command-line flag (e.g., `-t`) to enable/disable.
    81→    *   **Particles / Fluids:** (If time permits) Implement basic particle systems or fluid simulation, each controlled by a dedicated command-line flag.
    82→*   **`AUDITME.md` Criteria Addressed (Bonus):**
    83→    *   "Is it possible to add textures to the surface of the objects?"
    84→    *   "Is it possible to make reflective and/or refractive objects?"
    85→    *   "Is it possible to add particles?"
    86→    *   "Is it possible to add fluids?"
    87→
    88→### Phase 7: Required Demo Images
    89→*   **Objective:** Generate the four mandatory `.ppm` images at 800x600 resolution, demonstrating core functionalities and camera control.
    90→*   **Tasks:**
    91→    *   **Scene 1 - Single Sphere:** Create and render a scene with one sphere, simple lighting. (`AUDITME.md`: "Does one of these images consist of a scene with a sphere?")
    92→    *   **Scene 2 - Plane & Cube:** Create and render a scene with one flat plane and one cube, with demonstrably lower brightness than Scene 1. (`AUDITME.md`: "Does one of these images consist of a scene with a flat plane and a cube with lower brightness than in the sphere image?")
    93→    *   **Scene 3 - All Objects:** Create and render a scene featuring one of each object (sphere, cube, cylinder, plane), arranged clearly with proper lighting and shadows. (`AUDITME.md`: "Does one of these images consist of a scene with one of each object...")
    94→    *   **Scene 4 - Different Camera Angle:** Render Scene 3 from a distinctly different camera position and angle, demonstrating camera control. (`AUDITME.md`: "Does one of these images consist of a scene like the previous one, but with the camera in another position...")
    95→    *   Ensure all images are `800x600 .ppm` files. (`AUDITME.md`: "Did the student provide 4 .ppm pictures?")
    96→*   **`AUDITME.md` Criteria Addressed:** All specific image requirements are met by these tasks.
    97→
    98→### Phase 8: Documentation & Polish
    99→*   **Objective:** Provide comprehensive documentation and finalize the project for audit and usability.
   100→*   **Tasks:**
   101→    *   Create `README.md` for project overview and basic usage.
   102→    *   Create `DOCUMENTATION.md` (`CREATEME.md`: "clear documentation") containing:
   103→        *   Explanation of ray tracer features.
   104→        *   Code examples for:
   105→            *   Creating instances of each object (sphere, cube, plane, cylinder).
   106→            *   Changing scene brightness/light intensity.
   107→            *   Changing camera position and angle.
   108→        *   Usage instructions for the ray tracer (e.g., command-line arguments).
   109→        *   Guidance on scene configuration.
   110→    *   Perform code cleanup and refactoring (remove debug code, ensure consistent style, add high-value comments).
   111→    *   Conduct final comprehensive testing to verify all demo images, documentation accuracy, and edge cases.
   112→*   **`AUDITME.md` Criteria Addressed:** "Did the student provide clear documentation for the ray tracer on how to use it (create elements, change brightness, and move the camera)?"
   113→
   114→This workflow ensures a systematic approach to fulfilling all project requirements and passing the audit criteria, including the bonus features.