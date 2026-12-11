package com.pstouch.rebuild.bridge

/** JNI bridge to libpstouch_core.so (Rust engine). */
object PsTouchNative {
    init {
        System.loadLibrary("pstouch_core")
    }

    external fun docNew(width: Int, height: Int): Long
    external fun docFree(docPtr: Long)
    external fun docComposite(docPtr: Long, outRgba: ByteArray): Boolean
    external fun docInvertActive(docPtr: Long): Boolean
}
