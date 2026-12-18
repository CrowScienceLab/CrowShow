import { useEffect, useMemo, useRef, useState } from 'react';
import { parse, slideToSvgFile, type Presentation } from '@web-ppt/core';
import { PdfLoader } from '../pdf/pdfLoader';
import { convertPresentationInHanshow, openPresentationInHanshow } from '../utils/desktopBridge';
import './presentationPreview.css';

interface Props {
  name: string;
  bytes: Uint8Array;
  onClose: () => void;
  onOpen: () => void;
  onOpenPdf: (file: File) => void;
}

export default function PresentationPreview({ name, bytes, onClose, onOpen, onOpenPdf }: Props) {
  const [deck, setDeck] = useState<Presentation | null>(null);
  const [page, setPage] = useState(0);
  const [image, setImage] = useState('');
  const [error, setError] = useState('');
  const [comparison, setComparison] = useState<{ file: File; loader: PdfLoader } | null>(null);
  const [comparisonPages, setComparisonPages] = useState(0);
  const [comparisonError, setComparisonError] = useState('');
  const [hanshowMessage, setHanshowMessage] = useState('');
  const [exportingHanshow, setExportingHanshow] = useState(false);
  const stage = useRef<HTMLDivElement>(null);
  const referenceCanvas = useRef<HTMLCanvasElement>(null);
  const visibleSlides = useMemo(() => deck?.slides.flatMap((slide, index) => slide.hidden ? [] : [index]), [deck]);
  const skipsHiddenSlides = Boolean(deck && visibleSlides
    && comparisonPages === visibleSlides.length && comparisonPages !== deck.slides.length);
  const referencePage = skipsHiddenSlides ? (visibleSlides?.indexOf(page) ?? -1) + 1 : page + 1;
  const hasReferencePage = referencePage > 0 && referencePage <= comparisonPages;

  useEffect(() => {
    let active = true;
    let presentation: Presentation | undefined;
    void parse(bytes).then((result) => {
      presentation = result;
      if (!active) { result.dispose?.(); return; }
      if (!result.slides.length) throw new Error('Empty presentation');
      setDeck(result);
    }).catch(() => {
      if (active) setError('프레젠테이션을 열 수 없습니다. 파일 손상 또는 암호 보호 여부를 확인해 주세요.');
    });
    return () => { active = false; presentation?.dispose?.(); };
  }, [bytes]);

  useEffect(() => {
    if (!deck) return;
    let active = true;
    let url = '';
    // Image-only rendering keeps document SVG scripts and embedded navigation inactive.
    void slideToSvgFile(deck, deck.slides[page]).then((svg) => {
      if (!active) return;
      url = URL.createObjectURL(new Blob([svg], { type: 'image/svg+xml' }));
      setImage(url);
    }).catch(() => { if (active) setError('이 슬라이드를 그릴 수 없습니다. 다른 슬라이드는 계속 열 수 있습니다.'); });
    return () => { active = false; if (url) URL.revokeObjectURL(url); };
  }, [deck, page]);

  useEffect(() => {
    if (!comparison) return;
    let active = true;
    void comparison.loader.loadFromFile(comparison.file).then((info) => {
      if (active) setComparisonPages(info.totalSlides);
    }).catch(() => {
      if (active) setComparisonError('비교할 PDF를 열 수 없습니다.');
    });
    return () => { active = false; void comparison.loader.destroy(); };
  }, [comparison]);

  useEffect(() => {
    const loader = comparison?.loader;
    const canvas = referenceCanvas.current;
    if (!loader || !canvas || !hasReferencePage) return;
    let active = true;
    let cancel: (() => void) | undefined;
    void loader.getPage(referencePage).then((reference) => {
      if (!active) return;
      const original = reference.getViewport({ scale: 1 });
      const viewport = reference.getViewport({ scale: 1400 / Math.max(original.width, original.height) });
      const context = canvas.getContext('2d');
      if (!context) return;
      canvas.width = Math.round(viewport.width);
      canvas.height = Math.round(viewport.height);
      const task = reference.render({ canvas, canvasContext: context, viewport });
      cancel = () => task.cancel();
      return task.promise;
    }).catch(() => { if (active) setComparisonError('이 PDF 페이지를 그릴 수 없습니다.'); });
    return () => { active = false; cancel?.(); };
  }, [comparison, hasReferencePage, referencePage]);

  const count = deck?.slides.length ?? 0;
  const turn = (delta: number) => {
    const next = Math.max(0, Math.min(count - 1, page + delta));
    if (next === page) return;
    setImage('');
    setError('');
    if (comparisonPages) setComparisonError('');
    setPage(next);
  };
  const launchHanshow = async () => {
    try {
      await openPresentationInHanshow();
      setHanshowMessage('한쇼에서 PDF로 저장한 뒤 여기에서 비교 PDF를 선택하세요.');
    } catch (failure) {
      setHanshowMessage(failure instanceof Error ? failure.message : String(failure));
    }
  };
  const setReference = (file: File) => {
    setComparisonPages(0);
    setComparisonError('');
    setComparison({ file, loader: new PdfLoader() });
  };

  const exportHanshowPdf = async () => {
    setExportingHanshow(true);
    setHanshowMessage('한쇼에서 PDF로 변환 중…');
    try {
      const pdf = await convertPresentationInHanshow();
      const pdfName = name.replace(/\.pptx?$/i, '') + '-HanShow.pdf';
      setReference(new File([pdf], pdfName, { type: 'application/pdf' }));
      setHanshowMessage('한쇼 변환 PDF를 불러왔습니다.');
    } catch (failure) {
      setHanshowMessage(failure instanceof Error ? failure.message : String(failure));
    } finally {
      setExportingHanshow(false);
    }
  };

  return (
    <main className="app-container ppt-preview" tabIndex={-1} autoFocus onKeyDown={event => {
      if (!count || !['ArrowLeft', 'ArrowRight', 'PageUp', 'PageDown'].includes(event.key)) return;
      if (event.target instanceof HTMLInputElement) return;
      event.preventDefault();
      event.stopPropagation();
      turn(event.key === 'ArrowRight' || event.key === 'PageDown' ? 1 : -1);
    }}>
      <div className="ppt-preview-toolbar">
        <button className="command-button" onClick={onClose}>미리보기 닫기</button>
        <button className="command-button" onClick={onOpen}>문서 열기</button>
        <strong title={name}>{name}</strong>
        <span className="ppt-preview-source">Web-PPT 직접 표시</span>
        <button className="command-button" onClick={() => void stage.current?.requestFullscreen().catch(() => {})}>전체 화면</button>
        <button className="command-button primary" disabled={exportingHanshow} onClick={() => void exportHanshowPdf()}>한쇼로 PDF 변환</button>
        <button className="command-button" disabled={exportingHanshow} onClick={() => void launchHanshow()}>한쇼에서 원본 열기</button>
        <label className="command-button ppt-preview-reference">
          한쇼 PDF 비교
          <input type="file" accept=".pdf,application/pdf" onChange={event => {
            const file = event.currentTarget.files?.[0];
            event.currentTarget.value = '';
            if (!file) return;
            setReference(file);
          }} />
        </label>
        {comparison && comparisonPages > 0 &&
          <button className="command-button" onClick={() => onOpenPdf(comparison.file)}>PDF 작업 화면으로 열기</button>}
        {comparison && <button className="command-button" onClick={() => setComparison(null)}>비교 닫기</button>}
      </div>
      {hanshowMessage && <p className="ppt-preview-notice" role="status">{hanshowMessage}</p>}
      <div ref={stage} className="ppt-preview-stage">
        <div className="ppt-preview-panes">
          <section aria-label="직접 표시 슬라이드">
            {comparison && <h2>Web-PPT</h2>}
            <div className="ppt-preview-page">
              {image ? <img alt={`슬라이드 ${page + 1}`} src={image} onError={() => { setImage(''); setError('이 슬라이드를 표시할 수 없습니다.'); }} />
                : <p role="status">{error || '슬라이드 표시 중…'}</p>}
            </div>
          </section>
          {comparison && <section aria-label="한쇼 PDF 비교 페이지">
            <h2>한쇼 PDF · {comparison.file.name}</h2>
            <div className="ppt-preview-page">
              {(comparisonError || (comparisonPages > 0 && !hasReferencePage)) &&
                <p role="status">{comparisonError || (referencePage === 0
                  ? '이 슬라이드는 숨김 상태라 비교 PDF에 포함되지 않았습니다.'
                  : '이 번호에 해당하는 PDF 페이지가 없습니다.')}</p>}
              <canvas aria-label={`PDF ${referencePage}페이지`} ref={referenceCanvas}
                hidden={Boolean(comparisonError) || !hasReferencePage} />
            </div>
          </section>}
        </div>
        <nav className="ppt-preview-toolbar" aria-label="프레젠테이션 페이지 이동">
          <button className="command-button" disabled={page === 0} onClick={() => turn(-1)}>이전</button>
          <span aria-live="polite">{count ? page + 1 : 0} / {count}</span>
          <button className="command-button" disabled={page + 1 >= count} onClick={() => turn(1)}>다음</button>
          {comparison && comparisonPages > 0 && <span>비교 PDF {comparisonPages}쪽</span>}
        </nav>
      </div>
    </main>
  );
}
