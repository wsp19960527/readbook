import { useEditor, EditorContent } from "@tiptap/react";
import StarterKit from "@tiptap/starter-kit";
import { useEffect } from "react";
import { emptyTiptapDoc, parseTiptapDoc, type TiptapDoc } from "../../lib/notes/tiptap-doc";

interface Props {
  contentJson: string;
  onChange: (json: string) => void;
  placeholder?: string;
}

export function NoteEditor({ contentJson, onChange, placeholder = "写笔记…" }: Props) {
  const editor = useEditor({
    extensions: [StarterKit],
    content: parseTiptapDoc(contentJson) as TiptapDoc,
    editorProps: {
      attributes: {
        class: "note-editor-content",
        "data-placeholder": placeholder,
      },
    },
    onUpdate: ({ editor: ed }) => {
      onChange(JSON.stringify(ed.getJSON()));
    },
  });

  useEffect(() => {
    if (!editor) return;
    const current = JSON.stringify(editor.getJSON());
    if (current !== contentJson) {
      editor.commands.setContent(parseTiptapDoc(contentJson) as TiptapDoc, { emitUpdate: false });
    }
  }, [contentJson, editor]);

  if (!editor) return null;

  return (
    <div className="note-editor-shell">
      <div className="note-editor-toolbar" role="toolbar" aria-label="笔记格式">
        <button
          type="button"
          className={editor.isActive("bold") ? "active" : ""}
          onClick={() => editor.chain().focus().toggleBold().run()}
        >
          B
        </button>
        <button
          type="button"
          className={editor.isActive("italic") ? "active" : ""}
          onClick={() => editor.chain().focus().toggleItalic().run()}
        >
          I
        </button>
        <button
          type="button"
          className={editor.isActive("heading", { level: 2 }) ? "active" : ""}
          onClick={() => editor.chain().focus().toggleHeading({ level: 2 }).run()}
        >
          H
        </button>
        <button
          type="button"
          className={editor.isActive("bulletList") ? "active" : ""}
          onClick={() => editor.chain().focus().toggleBulletList().run()}
        >
          •
        </button>
      </div>
      <EditorContent editor={editor} />
    </div>
  );
}

export function newNoteContentJson(): string {
  return JSON.stringify(emptyTiptapDoc());
}
