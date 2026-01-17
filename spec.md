This repository will contain a Rust application that will do two things.

1.  Integrate the SuperpositionProvider that will keep polling for configuration changes from a Superposition server regularly.

2.  In parallel it will create x dimensions (d1 to dn), y keys (k1 to km) and z overrides (using a combination of the dimensions d1 to dn) in the same Superposition instance that the provider is configured with.  x, y, z are inputs to the program.  The superposition host, org, workspace are also command-line inputs to the program.  The keys types can be random and must include all types - primitive and Object types as well with appropriate json-schema.  All dimensions can be of string type with some of them being enums with upto 100 enumerations each.  Once these objects are created in the Superposition instance - it can stop.

3.  But the application needs to keep running to do memory profiling and analysis of memory footprint of the SuperpositionProvider.

Please share a plan for the same before implementation and remember to brainstorm for alternatives before coming up with the plan.
