use super::*;
use windows::{
    core::Interface,
    Win32::{
        Foundation::HMODULE,
        Graphics::{
            Direct3D::D3D_DRIVER_TYPE_HARDWARE,
            Direct3D11::*,
            Dxgi::{Common::*, *},
        },
    },
};
pub struct Capture {
    dup: IDXGIOutputDuplication,
    ctx: ID3D11DeviceContext,
    stage: ID3D11Texture2D,
    size: [usize; 2],
}
impl Capture {
    pub fn new() -> Res<Self> {
        unsafe {
            let mut dev = None;
            let mut context = None;
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut dev),
                None,
                Some(&mut context),
            )?;
            let dev = dev.ok_or("Missing graphics device")?;
            let adapter = dev.cast::<IDXGIDevice>()?.GetAdapter()?;
            for n in 0..16 {
                let Ok(out) = adapter.EnumOutputs(n) else {
                    break;
                };
                let d = out.GetDesc()?;
                if !d.AttachedToDesktop.as_bool()
                    || d.DesktopCoordinates.left != 0
                    || d.DesktopCoordinates.top != 0
                    || d.Rotation != DXGI_MODE_ROTATION_IDENTITY
                {
                    continue;
                }
                let dup = out.cast::<IDXGIOutput1>()?.DuplicateOutput(&dev)?;
                let mode = dup.GetDesc().ModeDesc;
                let size = [mode.Width as usize, mode.Height as usize];
                if !codec::valid(size) || mode.Format != DXGI_FORMAT_B8G8R8A8_UNORM {
                    return Err("Unsupported output".into());
                }
                let desc = D3D11_TEXTURE2D_DESC {
                    Width: mode.Width,
                    Height: mode.Height,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: mode.Format,
                    SampleDesc: DXGI_SAMPLE_DESC {
                        Count: 1,
                        Quality: 0,
                    },
                    Usage: D3D11_USAGE_STAGING,
                    CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                    ..Default::default()
                };
                let mut stage = None;
                dev.CreateTexture2D(&desc, None, Some(&mut stage))?;
                return Ok(Self {
                    dup,
                    ctx: context.ok_or("No context")?,
                    stage: stage.ok_or("No staging surface")?,
                    size,
                });
            }
            Err("Primary screen unavailable".into())
        }
    }
    pub fn read(&self, first: bool) -> Res<Option<codec::Screen>> {
        unsafe {
            let mut meta = DXGI_OUTDUPL_FRAME_INFO::default();
            let mut frame = None;
            if let Err(e) =
                self.dup
                    .AcquireNextFrame(if first { 150 } else { 0 }, &mut meta, &mut frame)
            {
                if e.code() == DXGI_ERROR_WAIT_TIMEOUT && !first {
                    return Ok(None);
                }
                return Err(e.into());
            }
            let result = (|| -> Res<_> {
                if !first && meta.LastPresentTime == 0 {
                    return Ok(None);
                }
                let src = frame.ok_or("No frame")?.cast::<ID3D11Texture2D>()?;
                self.ctx.CopyResource(&self.stage, &src);
                let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                self.ctx
                    .Map(&self.stage, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
                let [w, h] = self.size;
                let mut bgra = Vec::with_capacity(w * h * 4);
                if !mapped.pData.is_null() && mapped.RowPitch as usize >= w * 4 {
                    for y in 0..h {
                        bgra.extend_from_slice(std::slice::from_raw_parts(
                            (mapped.pData as *const u8).add(y * mapped.RowPitch as usize),
                            w * 4,
                        ))
                    }
                }
                self.ctx.Unmap(&self.stage, 0);
                if bgra.is_empty() {
                    return Err("No mapped pixels".into());
                }
                Ok(Some(codec::Screen {
                    size: self.size,
                    bgra,
                }))
            })();
            self.dup.ReleaseFrame()?;
            result
        }
    }
}
