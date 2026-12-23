use std::mem::ManuallyDrop;

use windows::core::{w, Interface, Result as WinResult};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Dxgi::{IDXGIDevice, IDXGISurface};

pub struct TextLayer {
    ctx: ID2D1DeviceContext,
    brush: ID2D1SolidColorBrush,
    format: IDWriteTextFormat,
    scale: f32,
}

impl TextLayer {
    pub unsafe fn new(
        device: &IDXGIDevice,
        target: &ID3D11Texture2D,
        scale: f32,
    ) -> Result<Self, String> {
        Self::create(device, target, scale).map_err(|e| format!("text layer: {e}"))
    }

    unsafe fn create(
        device: &IDXGIDevice,
        target: &ID3D11Texture2D,
        scale: f32,
    ) -> WinResult<Self> {
        let factory: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let ctx = factory
            .CreateDevice(device)?
            .CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
        let bitmap = ctx.CreateBitmapFromDxgiSurface(
            &target.cast::<IDXGISurface>()?,
            Some(&D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                colorContext: ManuallyDrop::new(None),
            }),
        )?;
        ctx.SetTarget(&bitmap);
        ctx.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        let white = D2D1_COLOR_F {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 1.0,
        };
        let brush = ctx.CreateSolidColorBrush(&white, None)?;

        let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
        let format = write.CreateTextFormat(
            w!("Segoe UI Variable Display"),
            None,
            DWRITE_FONT_WEIGHT_NORMAL,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            13.0 * scale,
            w!("en-us"),
        )?;
        format.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?;
        format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
        Ok(Self {
            format,
            ctx,
            brush,
            scale,
        })
    }

    pub unsafe fn draw(&self, width: f32, top: f32, text: &str, alpha: f32) -> WinResult<()> {
        let utf16: Vec<u16> = text.encode_utf16().collect();
        self.brush.SetOpacity(alpha * 0.65);
        self.ctx.BeginDraw();
        self.ctx.DrawText(
            &utf16,
            &self.format,
            &D2D_RECT_F {
                left: 0.0,
                top,
                right: width,
                bottom: top + 40.0 * self.scale,
            },
            &self.brush,
            D2D1_DRAW_TEXT_OPTIONS_CLIP,
            DWRITE_MEASURING_MODE_NATURAL,
        );
        self.ctx.EndDraw(None, None)
    }
}
