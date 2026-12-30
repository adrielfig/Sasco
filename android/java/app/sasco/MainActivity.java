package app.sasco;

import android.Manifest;
import android.app.Activity;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.graphics.Bitmap;
import android.media.AudioManager;
import android.media.projection.MediaProjectionManager;
import android.net.Uri;
import android.os.Bundle;
import android.view.KeyEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.ViewGroup.LayoutParams;
import android.view.WindowManager;
import android.webkit.MimeTypeMap;
import android.webkit.PermissionRequest;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
import android.webkit.WebMessage;
import android.webkit.WebMessagePort;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import java.io.IOException;
import java.util.Map;

/** Shows the page that comes inside the app, from page/, and shares the screen for it. */
public class MainActivity extends Activity {
    // Browsers trust this address, although nothing answers there: `Assets` does.
    private static final String HOST = "sasco.localhost";
    private static final String PAGE = "https://" + HOST + "/";

    // Codes of the requests to Android, to tell which one an answer belongs to
    private static final int SCREEN = 1;
    private static final int PAGE_REQUEST = 2;
    private static final int FILE = 3;

    private WebView page;
    private boolean loading;
    private WebMessagePort channel;
    private SoundOutput sound;
    private View fullscreen;
    private WebChromeClient.CustomViewCallback leaveFullscreen;
    private PermissionRequest pageRequest;
    private ValueCallback<Uri[]> fileRequest;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);

        page = new WebView(this);
        page.setBackgroundColor(getColor(R.color.background));
        WebSettings settings = page.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setDomStorageEnabled(true);
        settings.setMediaPlaybackRequiresUserGesture(false);
        page.setWebViewClient(new Assets());
        page.setWebChromeClient(new PageRequests());
        setContentView(page);

        ScreenService.onSharing = active -> tellPage("sharing " + active);
        page.loadUrl(PAGE);
        Update.check(this);
    }

    private void tellPage(String message) {
        channel.postMessage(new WebMessage(message));
    }

    /** Only the page gets the channel; the iframe of YouTube does not see it. */
    private void openChannel() {
        WebMessagePort[] ports = page.createWebMessageChannel();
        channel = ports[0];
        channel.setWebMessageCallback(new WebMessagePort.WebMessageCallback() {
            @Override
            public void onMessage(WebMessagePort port, WebMessage message) {
                String[] order = message.getData().split(" ");
                switch (order[0]) {
                    case "capture" -> captureScreen();
                    case "send" -> ScreenService.send(order[1]);
                    case "stop" -> ScreenService.stop();
                    case "output" -> sound.use(order[1]);
                    case "release-output" -> sound.release();
                }
            }
        });
        WebMessage server = new WebMessage(getString(R.string.server), new WebMessagePort[] {ports[1]});
        page.postWebMessage(server, Uri.parse(PAGE));
        closeSound();
        sound = new SoundOutput(this, kinds -> tellPage("outputs " + String.join(" ", kinds)));
    }

    private void closeSound() {
        if (sound != null) sound.close();
        sound = null;
    }

    @Override
    public boolean onKeyDown(int key, KeyEvent event) {
        int direction = switch (key) {
            case KeyEvent.KEYCODE_VOLUME_UP -> AudioManager.ADJUST_RAISE;
            case KeyEvent.KEYCODE_VOLUME_DOWN -> AudioManager.ADJUST_LOWER;
            default -> 0;
        };
        if (direction != 0 && sound != null && sound.changeVolume(direction)) return true;
        return super.onKeyDown(key, event);
    }

    @Override
    public void onBackPressed() {
        if (fullscreen != null) leaveFullscreen.onCustomViewHidden();
        else if (page.canGoBack()) page.goBack();
        else super.onBackPressed();
    }

    @Override
    protected void onDestroy() {
        ScreenService.stop();
        closeSound();
        page.destroy();
        super.onDestroy();
    }

    private void captureScreen() {
        // This permission is also the one to capture sound. Without it, the screen goes silent.
        if (has(Manifest.permission.RECORD_AUDIO)) askForScreen();
        else requestPermissions(new String[] {Manifest.permission.RECORD_AUDIO}, SCREEN);
    }

    private boolean has(String permission) {
        return checkSelfPermission(permission) == PackageManager.PERMISSION_GRANTED;
    }

    private void askForScreen() {
        startActivityForResult(getSystemService(MediaProjectionManager.class).createScreenCaptureIntent(), SCREEN);
    }

    @Override
    public void onRequestPermissionsResult(int request, String[] permissions, int[] results) {
        if (request == SCREEN) askForScreen();
        if (request == PAGE_REQUEST) answerPage(results.length > 0 && results[0] == PackageManager.PERMISSION_GRANTED);
    }

    private void answerPage(boolean allowed) {
        if (allowed) pageRequest.grant(pageRequest.getResources());
        else pageRequest.deny();
    }

    @Override
    protected void onActivityResult(int request, int result, Intent data) {
        if (request == FILE) {
            fileRequest.onReceiveValue(WebChromeClient.FileChooserParams.parseResult(result, data));
        } else if (result == RESULT_OK) {
            startForegroundService(new Intent(this, ScreenService.class).putExtra(ScreenService.PERMISSION, data));
        } else {
            ScreenService.onSharing.accept(false);
        }
    }

    private class Assets extends WebViewClient {
        @Override
        public WebResourceResponse shouldInterceptRequest(WebView view, WebResourceRequest request) {
            if (!HOST.equals(request.getUrl().getHost())) return null;
            String path = request.getUrl().getPath().substring(1);
            if (path.isEmpty()) path = "index.html";
            String extension = path.substring(path.lastIndexOf('.') + 1);
            String type = MimeTypeMap.getSingleton().getMimeTypeFromExtension(extension);
            try {
                return new WebResourceResponse(type, "utf-8", getAssets().open(path));
            } catch (IOException error) {
                return new WebResourceResponse(null, null, 404, "Not Found", Map.of(), null);
            }
        }

        // Also when the person leaves the room, which loads the page again
        @Override
        public void onPageStarted(WebView view, String url, Bitmap icon) {
            ScreenService.stop();
            loading = true;
        }

        // WebView also calls this when the page only changes its history.
        @Override
        public void onPageFinished(WebView view, String url) {
            if (loading) openChannel();
            loading = false;
        }

        @Override
        public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
            if (!request.isForMainFrame() || HOST.equals(request.getUrl().getHost())) return false;
            startActivity(new Intent(Intent.ACTION_VIEW, request.getUrl()));
            return true;
        }
    }

    private class PageRequests extends WebChromeClient {
        @Override
        public void onPermissionRequest(PermissionRequest request) {
            // The YouTube iframe asks for other things; Sasco asks for the microphone or the camera.
            if (!HOST.equals(request.getOrigin().getHost())) {
                request.deny();
                return;
            }
            pageRequest = request;
            boolean camera = request.getResources()[0].equals(PermissionRequest.RESOURCE_VIDEO_CAPTURE);
            String permission = camera ? Manifest.permission.CAMERA : Manifest.permission.RECORD_AUDIO;
            if (has(permission)) answerPage(true);
            else requestPermissions(new String[] {permission}, PAGE_REQUEST);
        }

        @Override
        public boolean onShowFileChooser(WebView view, ValueCallback<Uri[]> answer, FileChooserParams params) {
            fileRequest = answer;
            // The gallery does not tell the date of a video, and without a fixed date the WebView thinks
            // that the file changed and refuses to read it. This other chooser tells it.
            startActivityForResult(params.createIntent().setAction(Intent.ACTION_OPEN_DOCUMENT), FILE);
            return true;
        }

        @Override
        public void onShowCustomView(View view, CustomViewCallback callback) {
            fullscreen = view;
            leaveFullscreen = callback;
            addContentView(view, new LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT));
            view.setSystemUiVisibility(View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                    | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY);
        }

        @Override
        public void onHideCustomView() {
            ((ViewGroup) fullscreen.getParent()).removeView(fullscreen);
            fullscreen = null;
        }
    }
}
