package app.sasco;

import android.Manifest;
import android.app.Activity;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.media.projection.MediaProjectionManager;
import android.net.Uri;
import android.os.Bundle;
import android.view.View;
import android.view.ViewGroup;
import android.view.ViewGroup.LayoutParams;
import android.view.WindowManager;
import android.webkit.JavascriptInterface;
import android.webkit.PermissionRequest;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;

/** Shows the website of Sasco and gives it what the browser of a phone does not: sharing the screen. */
public class MainActivity extends Activity {
    // Codes of the requests to Android, to tell which one an answer belongs to
    private static final int SCREEN = 1;
    private static final int MIC = 2;
    private static final int FILE = 3;

    private String host;
    private WebView page;
    private View fullscreen;
    private WebChromeClient.CustomViewCallback leaveFullscreen;
    private PermissionRequest micRequest;
    private ValueCallback<Uri[]> fileRequest;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        host = getString(R.string.host);

        page = new WebView(this);
        page.setBackgroundColor(getColor(R.color.background));
        WebSettings settings = page.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setDomStorageEnabled(true);
        settings.setMediaPlaybackRequiresUserGesture(false);
        page.addJavascriptInterface(new PageBridge(), "SascoApp");
        page.setWebViewClient(new Links());
        page.setWebChromeClient(new PageRequests());
        setContentView(page);

        ScreenService.onSharing = active -> page.evaluateJavascript("onAppScreen(" + active + ")", null);
        open(getIntent());
        Update.check(this);
    }

    @Override
    protected void onNewIntent(Intent intent) {
        open(intent);
    }

    private void open(Intent intent) {
        Uri link = intent.getData();
        if (link != null) page.loadUrl(link.toString());
        else if (page.getUrl() == null) page.loadUrl("https://" + host);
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
        page.destroy();
        super.onDestroy();
    }

    /** What the page can call, in public/screen.js. */
    private class PageBridge {
        @JavascriptInterface
        public void captureScreen() {
            // This permission is also the one to capture sound. Without it, the screen goes silent.
            runOnUiThread(() -> {
                if (canRecordAudio()) askForScreen();
                else requestPermissions(new String[] {Manifest.permission.RECORD_AUDIO}, SCREEN);
            });
        }

        @JavascriptInterface
        public void sendScreen(String url) {
            // The YouTube iframe also sees this object; the screen may only go to Sasco.
            if (url.startsWith("wss://" + host + "/")) runOnUiThread(() -> ScreenService.send(url));
        }

        @JavascriptInterface
        public void stopScreen() {
            runOnUiThread(ScreenService::stop);
        }
    }

    private boolean canRecordAudio() {
        return checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED;
    }

    private void askForScreen() {
        startActivityForResult(getSystemService(MediaProjectionManager.class).createScreenCaptureIntent(), SCREEN);
    }

    @Override
    public void onRequestPermissionsResult(int request, String[] permissions, int[] results) {
        if (request == SCREEN) askForScreen();
        if (request == MIC) answerMicRequest();
    }

    private void answerMicRequest() {
        if (canRecordAudio()) micRequest.grant(new String[] {PermissionRequest.RESOURCE_AUDIO_CAPTURE});
        else micRequest.deny();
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

    private class Links extends WebViewClient {
        @Override
        public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
            if (!request.isForMainFrame() || host.equals(request.getUrl().getHost())) return false;
            startActivity(new Intent(Intent.ACTION_VIEW, request.getUrl()));
            return true;
        }
    }

    private class PageRequests extends WebChromeClient {
        @Override
        public void onPermissionRequest(PermissionRequest request) {
            // The YouTube iframe asks for other things; Sasco only asks for the microphone.
            if (!host.equals(request.getOrigin().getHost())) {
                request.deny();
                return;
            }
            micRequest = request;
            if (canRecordAudio()) answerMicRequest();
            else requestPermissions(new String[] {Manifest.permission.RECORD_AUDIO}, MIC);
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
