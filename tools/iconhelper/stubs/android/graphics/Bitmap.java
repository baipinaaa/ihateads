package android.graphics;
import java.io.OutputStream;
public class Bitmap {
    public enum Config { ARGB_8888 }
    public enum CompressFormat { PNG }
    public static Bitmap createBitmap(int width, int height, Config config) { return null; }
    public boolean compress(CompressFormat format, int quality, OutputStream out) { return false; }
    public void recycle() {}
}
