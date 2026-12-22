// Lists the calls of the integer overloads of Mathf/Rand and the integer divisions whose result becomes a float: easy to get wrong in the port.
// javac -d /tmp/ia oracle/audit/IntAudit.java && java -cp /tmp/ia IntAudit <Mindustry.jar>:target/javagen/annotations ../Mindustry-160.8/core/src ../Mindustry-160.8/annotations/src/main/java
import com.sun.source.tree.*;
import com.sun.source.util.*;
import javax.lang.model.element.*;
import javax.lang.model.type.*;
import javax.tools.*;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.stream.*;


public class IntAudit{
    public static void main(String[] args) throws Exception{
        JavaCompiler c = ToolProvider.getSystemJavaCompiler();
        List<File> files = new ArrayList<>();
        for(int i = 1; i < args.length; i++) try(Stream<Path> s = Files.walk(Paths.get(args[i]))){ s.filter(p -> p.toString().endsWith(".java")).forEach(p -> files.add(p.toFile())); }
        StandardJavaFileManager fm = c.getStandardFileManager(null, null, null);
        JavacTask task = (JavacTask)c.getTask(new PrintWriter(new StringWriter()), fm, d -> {}, List.of("-proc:none", "-cp", args[0], "-nowarn"), null, fm.getJavaFileObjectsFromFiles(files));
        Trees trees = Trees.instance(task);
        List<CompilationUnitTree> units = new ArrayList<>();
        for(CompilationUnitTree u : task.parse()) units.add(u);
        task.analyze();
        for(CompilationUnitTree u : units){
            String file = Paths.get(args[1]).toAbsolutePath().getParent().relativize(Paths.get(u.getSourceFile().toUri())).toString();
            new TreePathScanner<Void, Void>(){
                void out(String kind, Tree t){
                    long pos = trees.getSourcePositions().getStartPosition(u, t);
                    System.out.println(kind + "\t" + file + ":" + u.getLineMap().getLineNumber(pos) + "\t" + t.toString().replace('\n', ' '));
                }
                boolean isInt(TypeMirror t){
                    return t != null && (t.getKind() == TypeKind.INT || t.getKind() == TypeKind.SHORT || t.getKind() == TypeKind.BYTE || t.getKind() == TypeKind.CHAR);
                }
                boolean isFloat(TypeMirror t){
                    return t != null && (t.getKind() == TypeKind.FLOAT || t.getKind() == TypeKind.DOUBLE);
                }
                @Override public Void visitMethodInvocation(MethodInvocationTree t, Void v){
                    Element e = trees.getElement(new TreePath(getCurrentPath(), t.getMethodSelect()));
                    if(e instanceof ExecutableElement m){
                        String owner = m.getEnclosingElement().toString(), name = m.getSimpleName().toString();
                        boolean math = owner.equals("arc.math.Mathf") || owner.equals("arc.math.Rand");
                        if(math && Set.of("range", "random", "clamp", "randomSeed", "randomSeedRange", "round").contains(name) && !m.getParameters().isEmpty() && isInt(m.getParameters().get(0).asType())) out(name + "(int)", t);
                    }
                    return super.visitMethodInvocation(t, v);
                }
                @Override public Void visitBinary(BinaryTree t, Void v){
                    if(t.getKind() == Tree.Kind.DIVIDE){
                        TypeMirror l = trees.getTypeMirror(new TreePath(getCurrentPath(), t.getLeftOperand())), r = trees.getTypeMirror(new TreePath(getCurrentPath(), t.getRightOperand()));
                        if(isInt(l) && isInt(r)){
                            // does the result meet a float? (climb through the parentheses and the integer operations)
                            TreePath p = getCurrentPath().getParentPath();
                            boolean fl = false;
                            while(p != null){
                                Tree q = p.getLeaf();
                                if(q instanceof ParenthesizedTree || q instanceof UnaryTree){ p = p.getParentPath(); continue; }
                                if(q instanceof BinaryTree || q instanceof ConditionalExpressionTree){
                                    TypeMirror m = trees.getTypeMirror(p);
                                    if(isFloat(m)){ fl = true; break; }
                                    if(!isInt(m)) break;
                                    p = p.getParentPath();
                                    continue;
                                }
                                if(q instanceof MethodInvocationTree call){
                                    Element e = trees.getElement(new TreePath(p, call.getMethodSelect()));
                                    if(e instanceof ExecutableElement m) for(var param : m.getParameters()) if(isFloat(param.asType())) fl = true;
                                }else if(q instanceof AssignmentTree || q instanceof CompoundAssignmentTree) fl = isFloat(trees.getTypeMirror(p));
                                else if(q instanceof VariableTree var) fl = isFloat(trees.getTypeMirror(new TreePath(p, var.getType() == null ? var : var.getType())));
                                else if(q instanceof NewClassTree || q instanceof ReturnTree) fl = true;
                                break;
                            }
                            if(fl) out("div", t);
                        }
                    }
                    return super.visitBinary(t, v);
                }
            }.scan(u, null);
        }
    }
}
