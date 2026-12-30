package app.sasco;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.pm.PackageInfo;
import android.content.pm.PackageInstaller;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.FileUtils;
import android.util.Log;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URL;

/** Offers the new version of the app when GitHub has one. */
public class Update extends BroadcastReceiver {
    private static final String LATEST = "https://github.com/adrielfig/Sasco/releases/latest";
    private static final String ANSWER = "app.sasco.INSTALL_ANSWER";

    static void check(Activity activity) {
        new Thread(() -> {
            try {
                PackageManager packages = activity.getPackageManager();
                PackageInfo installed = packages.getPackageInfo(activity.getPackageName(), 0);
                if (latestTag().equals("v" + installed.versionName)) return;

                // An app built with the address of a server only gets updates from there, because the
                // one of GitHub has no address. That file may take a while to be newer.
                String server = activity.getString(R.string.server);
                String site = server.isEmpty() ? LATEST + "/download" : "https://" + server;
                File file = new File(activity.getCacheDir(), "update.apk");
                download(site + "/sasco.apk", file);
                PackageInfo update = packages.getPackageArchiveInfo(file.getPath(), 0);
                if (update == null || update.getLongVersionCode() <= installed.getLongVersionCode()) return;

                activity.runOnUiThread(() -> ask(activity, update.versionName, file));
            } catch (IOException | PackageManager.NameNotFoundException error) {
                Log.w("Sasco", "Could not look for a new version", error);
            }
        }).start();
    }

    /** GitHub answers with a redirect to the page of the latest release, which ends with its tag. */
    private static String latestTag() throws IOException {
        HttpURLConnection connection = (HttpURLConnection) new URL(LATEST).openConnection();
        connection.setInstanceFollowRedirects(false);
        String page = connection.getHeaderField("Location");
        connection.disconnect();
        if (page == null) throw new IOException("GitHub did not tell the latest release");
        return Uri.parse(page).getLastPathSegment();
    }

    private static void download(String url, File file) throws IOException {
        try (InputStream in = new URL(url).openStream(); OutputStream out = new FileOutputStream(file)) {
            FileUtils.copy(in, out);
        }
    }

    private static void ask(Activity activity, String version, File file) {
        if (activity.isFinishing()) return;
        new AlertDialog.Builder(activity)
                .setMessage(activity.getString(R.string.new_version, version))
                .setPositiveButton(R.string.update, (dialog, button) -> install(activity, file))
                .setNegativeButton(R.string.later, null)
                .show();
    }

    private static void install(Activity activity, File file) {
        PackageInstaller installer = activity.getPackageManager().getPackageInstaller();
        var params = new PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL);
        try (PackageInstaller.Session session = installer.openSession(installer.createSession(params))) {
            try (InputStream in = new FileInputStream(file);
                    OutputStream out = session.openWrite("sasco", 0, file.length())) {
                FileUtils.copy(in, out);
            }
            activity.registerReceiver(new Update(), new IntentFilter(ANSWER), Context.RECEIVER_NOT_EXPORTED);
            Intent answer = new Intent(ANSWER).setPackage(activity.getPackageName());
            session.commit(PendingIntent.getBroadcast(activity, 0, answer, PendingIntent.FLAG_MUTABLE).getIntentSender());
        } catch (IOException error) {
            Log.w("Sasco", "Could not install the new version", error);
        }
    }

    /** Before installing, Android gives the app a screen to show, where the person confirms. */
    @Override
    public void onReceive(Context activity, Intent answer) {
        activity.unregisterReceiver(this);
        Intent confirmation = answer.getParcelableExtra(Intent.EXTRA_INTENT);
        if (confirmation != null) activity.startActivity(confirmation);
    }
}
