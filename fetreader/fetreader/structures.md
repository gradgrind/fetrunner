# Data Structures

The structure of the input file should be retained in the internal representation, so that this can be exported to an XML file that is essentially the same as the input file, apart from whitespace between elements.

The internal representation should be editable, but it should be possible to maintain references to nodes which don't change over edits. This latter condition suggests linked rather than vectorised lists, at least for the higher level nodes. Leaf-level lists could probably be represented as vectors if no references to individual entries are retained.

In C++ I can use classes to represent the individual node structures. Each of these can have its own writer, which might treat certain fields in a special way. One case which springs to mind is the missing ID field for constraints. I could add this to the internal representation, but on exporting it to a new FET file this field would not be used – it could perhaps be incorporated into the Comments field, but then I would also need to be able to read these embedded IDs. 