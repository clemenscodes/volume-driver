# volume_core_configuration

The text format of the metadata of LVM2. `Section::try_from(&str)` reads a text into the root
section, whose entries are assignments, `key = value`, and nested sections, `name { ... }`. A value
is an integer, a decimal, a string between quotation marks with backslash escapes, or a list of
these between brackets, and a comment runs from `#` to the end of the line. The parser walks the
text with a stack of open sections, never recursively, and every error names the offset in the
text where it lies.
