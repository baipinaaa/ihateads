package io.github.ihateads.iconhelper;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.drawable.Drawable;
import android.os.Looper;
import java.io.ByteArrayOutputStream;
import java.io.DataInputStream;
import java.io.DataOutputStream;
import java.io.EOFException;
import java.io.FileDescriptor;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;

/**
 * Resolves real Android launcher icons through PackageManager.
 *
 * Protocol on stdin/stdout (all integers are big-endian):
 *   request:  int32 length, length bytes of UTF-8 package name (1..255)
 *   response: int32 length, length bytes of PNG (0 = package has no icon / failed)
 *
 * Runs inside app_process; stdout is reserved for this binary protocol.
 */
public final class IconHelper {
    private static final int ICON_SIZE = 192;
    private static final int MAX_PKG_LEN = 255;

    public static void main(String[] args) throws Exception {
        try {
            Looper.prepareMainLooper();
            Class<?> atClass = Class.forName("android.app.ActivityThread");
            Object activityThread = atClass.getMethod("systemMain").invoke(null);
            Context context = (Context) atClass.getMethod("getSystemContext").invoke(activityThread);
            android.content.pm.PackageManager pm = context.getPackageManager();

            DataInputStream in = new DataInputStream(new FileInputStream(FileDescriptor.in));
            DataOutputStream out = new DataOutputStream(new FileOutputStream(FileDescriptor.out));
            while (true) {
                int len;
                try {
                    len = in.readInt();
                } catch (EOFException eof) {
                    return;
                }
                if (len <= 0 || len > MAX_PKG_LEN) {
                    return;
                }
                byte[] name = new byte[len];
                in.readFully(name);
                String pkg = new String(name, StandardCharsets.UTF_8);
                byte[] png = renderIcon(pm, pkg);
                if (png == null) {
                    out.writeInt(0);
                } else {
                    out.writeInt(png.length);
                    out.write(png);
                }
                out.flush();
            }
        } catch (Throwable t) {
            try {
                System.err.println("IconHelper fatal: " + t);
            } catch (Throwable ignored) {
            }
            System.exit(1);
        }
    }

    private static byte[] renderIcon(android.content.pm.PackageManager pm, String pkg) {
        try {
            Drawable drawable = pm.getApplicationIcon(pkg);
            if (drawable == null) {
                return null;
            }
            Bitmap bitmap = Bitmap.createBitmap(ICON_SIZE, ICON_SIZE, Bitmap.Config.ARGB_8888);
            Canvas canvas = new Canvas(bitmap);
            drawable.setBounds(0, 0, ICON_SIZE, ICON_SIZE);
            drawable.draw(canvas);
            ByteArrayOutputStream out = new ByteArrayOutputStream();
            if (!bitmap.compress(Bitmap.CompressFormat.PNG, 100, out)) {
                bitmap.recycle();
                return null;
            }
            bitmap.recycle();
            return out.toByteArray();
        } catch (Throwable t) {
            return null;
        }
    }
}
