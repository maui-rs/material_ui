// Refresh with androidx.compose.material3:material3-android:1.5.0 and its
// runtime dependencies on the Java classpath. From the repository root run
// java tools/ExportShapes.java > src/shapes/data.rs
// Cargo consumes only the resulting control points.
import androidx.compose.material3.MaterialShapes;
import androidx.graphics.shapes.RoundedPolygon;
import java.util.Arrays;
import java.util.Comparator;

class ExportShapes {
    private static int unit(float value) {
        if (!(value >= -0.000001f && value <= 1.000001f)) throw new IllegalArgumentException("Unnormalized coordinate " + value);
        return Math.round(value * 65535);
    }

    public static void main(String[] args) throws ReflectiveOperationException {
        var shapes = MaterialShapes.Companion;
        var methods = Arrays.stream(shapes.getClass().getMethods())
            .filter(method -> method.getReturnType() == RoundedPolygon.class
                && method.getParameterCount() == 0 && method.getName().startsWith("get"))
            .sorted(Comparator.comparing(method -> method.getName()))
            .toList();
        System.out.println("// Generated from AndroidX MaterialShapes 1.5.0 by tools/ExportShapes.java.");
        System.out.println("// Each row stores two controls and the endpoint in normalized unsigned 16-bit coordinates.");
        System.out.println("use super::Shape;\n");
        System.out.println("impl Shape {");
        System.out.println("    pub(super) fn cubics(self) -> &'static [[u16; 6]] {");
        System.out.println("        match self {");
        for (var method : methods) {
            var curve = (RoundedPolygon) method.invoke(shapes);
            var segments = curve.getCubics();
            var previous = segments.get(segments.size() - 1);
            System.out.println("            Self::" + method.getName().substring(3) + " => &[");
            for (var c : segments) {
                if (c.getAnchor0X() != previous.getAnchor1X() ||
                    c.getAnchor0Y() != previous.getAnchor1Y()) {
                    throw new IllegalArgumentException("Open path");
                }
                System.out.printf("                [%d, %d, %d, %d, %d, %d],%n",
                    unit(c.getControl0X()), unit(c.getControl0Y()),
                    unit(c.getControl1X()), unit(c.getControl1Y()),
                    unit(c.getAnchor1X()), unit(c.getAnchor1Y()));
                previous = c;
            }
            System.out.println("            ],");
        }
        System.out.println("        }\n    }\n}");
    }
}
