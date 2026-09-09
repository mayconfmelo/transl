#import "/src/lib.typ": transl
#set page(height: auto, width: auto, margin: 1em)

#transl(
  lang: "pt",
  data: ```
  test = { DATETIME($date, dateStyle: "full") }
  ```.text
)
#set text(lang: "pt")

#transl("test", date: datetime(year: 2025, month: 5, day: 1))