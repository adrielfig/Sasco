package app.sasco;

import android.Manifest;
import android.app.Activity;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.Service;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.content.pm.ServiceInfo;
import android.content.res.Configuration;
import android.graphics.Point;
import android.hardware.display.DisplayManager;
import android.media.projection.MediaProjection;
import android.media.projection.MediaProjectionManager;
import android.os.Build;
import android.os.IBinder;
import android.view.Display;
import java.util.function.Consumer;

/** Android only allows capturing the screen while a service runs. The capture itself is in Rust, in src/. */
public class ScreenService extends Service {
    static final String PERMISSION = "permission";
    private static final String CHANNEL = "screen";

    /** Gets true when the capture begins and false when it ends without the page asking. */
    static Consumer<Boolean> onSharing;
    private static ScreenService running;

    private MediaProjection projection;

    static {
        System.loadLibrary("sasco");
    }

    private static native void startCapture(MediaProjection projection, String url, int width, int height);
    private static native void resizeCapture(int width, int height);
    private static native void stopCapture();

    static void send(String url) {
        if (running == null) return;
        Point size = running.screenSize();
        startCapture(running.projection, url, size.x, size.y);
    }

    static void stop() {
        if (running != null) running.stopSelf();
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int id) {
        showNotification();
        release(); // the last capture, when the person shares again
        projection = getSystemService(MediaProjectionManager.class)
                .getMediaProjection(Activity.RESULT_OK, intent.getParcelableExtra(PERMISSION));
        projection.registerCallback(callback, null);
        running = this;
        onSharing.accept(true);
        return START_NOT_STICKY;
    }

    private void showNotification() {
        getSystemService(NotificationManager.class).createNotificationChannel(
                new NotificationChannel(CHANNEL, getString(R.string.sharing), NotificationManager.IMPORTANCE_LOW));
        Notification notification = new Notification.Builder(this, CHANNEL)
                .setSmallIcon(R.drawable.notification)
                .setContentTitle(getString(R.string.sharing))
                .build();

        int type = ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROJECTION;
        // Keeps the microphone of the room working while the person shows another app.
        if (checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED) {
            type |= ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE;
        }
        startForeground(1, notification, type);
    }

    private final MediaProjection.Callback callback = new MediaProjection.Callback() {
        @Override
        public void onStop() {
            onSharing.accept(false);
            stopSelf();
        }

        @Override
        public void onCapturedContentResize(int width, int height) {
            resizeCapture(width, height);
        }
    };

    // Before Android 14 there is no onCapturedContentResize.
    @Override
    public void onConfigurationChanged(Configuration configuration) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) return;
        Point size = screenSize();
        resizeCapture(size.x, size.y);
    }

    private Point screenSize() {
        Point size = new Point();
        getSystemService(DisplayManager.class).getDisplay(Display.DEFAULT_DISPLAY).getRealSize(size);
        return size;
    }

    private void release() {
        stopCapture();
        if (projection == null) return;
        projection.unregisterCallback(callback);
        projection.stop();
    }

    @Override
    public void onDestroy() {
        release();
        running = null;
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }
}
