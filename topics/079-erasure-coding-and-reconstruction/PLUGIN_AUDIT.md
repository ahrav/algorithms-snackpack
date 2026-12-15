# Topic 079 no-change audit

Inspected source origin/main c96924ff9c2946c995663ee10825d53ee53deb7f.
The durability-and-data-loss-math skill owns erasure-code recovery predicates,
placement and loss claims. Its placement-and-hazards reference requires unique
fragment positions, any-k recovery only for MDS codes, and rank over the code's
field for other linear codes. It links the Reed-Solomon generator specification.
The durable-write-path device-and-cache-layers reference requires reconstructing
missing bytes from surviving evidence and comparing against independently
recorded contents. It separates parity consistency from original-data recovery.

Those contracts cover the material selection and validation risks observed in
this lesson. The new arithmetic implementation and timing comparison remain
in algorithms-snackpack. The bounded audit found no additional source defect
or material instruction gap in the relevant owners. No Topic 079 plugin edit,
model run or plugin PR is justified. Topic 078 evidence remains separate.
