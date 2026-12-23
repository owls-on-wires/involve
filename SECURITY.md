# Security

A fault that lets a file or a request someone else wrote do harm through
Involve is reported by mail to <owls+involve@mnty.sh>, not through the public
issue tracker, so that a fix can ship before the fault is described in
public. Anything else is an ordinary issue ([ISSUES.md](ISSUES.md)).

The report holds the version (`involve version`), the platform, and the
smallest input that shows the fault: a scene file, a mesh, a packed
`.iscene` or `.isim`, or a request to the viewer's server. Say what the
input does that it should not, and quote the output exactly.

What counts: Involve reads scene files, STL meshes, `.iscene` and `.isim`
files that someone else may have written, and `involve view` and
`involve serve` run a web server on the loopback address of the machine
alone. A crafted file that crashes a reader, reads or writes outside its
bounds, or runs code is in scope, and so is anything that makes the
server reachable from another machine or lets a request read a file the
run did not write. A scene that runs slowly or gives a wrong number is an
ordinary issue.

A report gets an acknowledgement within a few days and a fix in the next
release, named in the CHANGELOG. The reporter is named there if they wish
and not otherwise.
