# Dot matrix bitmap graphics converter

Very hacky converter I wrote to render PDF documents
to a format that my Start LC24-20 dot matrix printer can understand.
I'm pretty sure it's some sort of standard, so might work
with other printers.
It's not the most efficient approach but honestly writing it from scratch
is easier (for me) than doing tech archaelogy to set up
ancient printer drivers that are twice my age.

VERY MESSY UNFINISHED CODE so read it before you run it
to prevent explosions.
I wrote this half-distracted and also didn't know much rust back then.
If you actually want to use this for anything please open issue on gh
and I will clean this up.

- There's two subcommands, `render` and `convert`.
- `render` renders pdf pages to png using libpdfium (you need to go and
  find `libpdfium.so` it's FOSS and binary builds are vailable)
- `convert` converts images to the printer escape sequences.
    Simple threshold on the image pixels to choosen between black and white
    no fancy dithering or font hinting or anything
- This method is slow. Only prints left-to-right
    so have to wait for print head to move right-to-left.
    Pretty sure there should be a way to send bitmap data in reverse
    so can print when moving right-to-left as well but idk.
    Also takes long time to skip large blank areas of page
    because it still sends the image data.
- printer has 8bit and 24bit mode with different densities.
    This uses 24bit mode with tripple density because that
    gives best resolutiuon and also 1:1 aspect ratio
    so don't have to stretch image beforehand.
    There is also 6x density mode but I think that just skips every
    other row of pixels.
    Also sets custom line spacing to make sure the lines of 24 dots are
    right on top of each other with no gap or overlap.
    This is not the default line spacing mode I had to find
    it experimentally
- After that you should be able to just `cat` the files into
    `/dev/usb/lp0` (printer connected via usb -> parallel converter)
    or `/dev/lp0` (printer connected via motherboard parallel port)
    after setting the correct permissions.
- Shell script `1by1.sh` helps print multiple pages when you don't
    have an automatic document feeder.
    Manual tells me there is a page feeder accessory for this printer
    but I don't have it (yet).

## Other misc notes about hardware

- Ink tape is same format as for typewriters, can buy on aliexpress very cheap
- use soldering iron with a tip you don't care about on low heat to
    melt the ribbon closed into a mobius strip
- I am told you can re-ink the tape but honestly just buying new
    tape is cheaper and less labor-intensive methinks.
    Tape also gets worn out over time (like, the material itself),
    especially if it gets stuck and one spot gets hammered.
    Like, it will tear a hole in it.
- To prevent tape jams lube all moving parts in tape cartridge
    with silicone based lube ("o-ring luve").
    Also spray a crapload of wd40 in there
    just to make sure
- can check for tape jams by spinning the cartridge with a very large
    philips bit on an electric screwdriver

