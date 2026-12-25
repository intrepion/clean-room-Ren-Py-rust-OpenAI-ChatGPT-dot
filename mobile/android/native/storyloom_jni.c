#include <jni.h>
#include "storyloom_mobile.h"

JNIEXPORT jbyteArray JNICALL Java_com_intrepion_storyloom_NativeEngine_nativeExchange(
    JNIEnv *env, jobject self, jint op, jint arg, jbyteArray input) {
    (void)self;
    jsize length = (*env)->GetArrayLength(env, input);
    uint8_t *buffer = sl_input_buffer((size_t)length);
    if (buffer == NULL) {
        jclass error = (*env)->FindClass(env, "java/lang/IllegalArgumentException");
        if (error) (*env)->ThrowNew(env, error, "Input exceeds size limit");
        return NULL;
    }
    if (length > 0) {
        (*env)->GetByteArrayRegion(env, input, 0, length, (jbyte *)buffer);
        if ((*env)->ExceptionCheck(env)) return NULL;
    }
    jbyte status = (jbyte)sl_execute((uint32_t)op, (uint32_t)arg);
    size_t size = sl_output_len();
    if (size > (size_t)INT32_MAX - 1) {
        jclass error = (*env)->FindClass(env, "java/lang/IllegalStateException");
        if (error) (*env)->ThrowNew(env, error, "Native output exceeds size limit");
        return NULL;
    }
    jbyteArray output = (*env)->NewByteArray(env, (jsize)size + 1);
    if (!output) return NULL;
    (*env)->SetByteArrayRegion(env, output, 0, 1, &status);
    if ((*env)->ExceptionCheck(env)) return NULL;
    if (size) (*env)->SetByteArrayRegion(env, output, 1, (jsize)size, (const jbyte *)sl_output_ptr());
    return output;
}
