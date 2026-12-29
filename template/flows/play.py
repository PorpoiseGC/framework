def flow(gc):
    gc.wait_seconds(1); gc.shot('start')
    gc.press('A'); gc.wait_seconds(1); gc.shot('jumped')
