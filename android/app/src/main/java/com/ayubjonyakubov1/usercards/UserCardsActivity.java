package com.ayubjonyakubov1.usercards;

import android.content.Intent;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.net.Uri;
import android.os.Bundle;
import android.widget.Toast;
import com.google.androidgamesdk.GameActivity;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;

public final class UserCardsActivity extends GameActivity {
    private static final int PICK_PROFILE_PHOTO = 701;

    public void pickProfilePhoto() {
        Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
        intent.addCategory(Intent.CATEGORY_OPENABLE);
        intent.setType("image/*");
        startActivityForResult(intent, PICK_PROFILE_PHOTO);
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode != PICK_PROFILE_PHOTO || resultCode != RESULT_OK || data == null) {
            return;
        }

        Uri uri = data.getData();
        if (uri == null) {
            return;
        }

        try (InputStream input = getContentResolver().openInputStream(uri)) {
            if (input == null) {
                return;
            }
            Bitmap bitmap = BitmapFactory.decodeStream(input);
            if (bitmap == null) {
                return;
            }

            int largestSide = Math.max(bitmap.getWidth(), bitmap.getHeight());
            float scale = Math.min(1.0f, 1024.0f / largestSide);
            int width = Math.max(1, Math.round(bitmap.getWidth() * scale));
            int height = Math.max(1, Math.round(bitmap.getHeight() * scale));
            Bitmap resized = Bitmap.createScaledBitmap(bitmap, width, height, true);

            File photo = new File(getFilesDir(), "usercards-profile.jpg");
            try (FileOutputStream output = new FileOutputStream(photo)) {
                resized.compress(Bitmap.CompressFormat.JPEG, 88, output);
            }
            if (resized != bitmap) {
                resized.recycle();
            }
            bitmap.recycle();
            nativeOnPhotoSelected(photo.getAbsolutePath());
        } catch (Exception error) {
            Toast.makeText(this, "Не удалось открыть выбранное фото", Toast.LENGTH_SHORT).show();
        }
    }

    private static native void nativeOnPhotoSelected(String path);
}
