
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_6f1fba70(void)

{
  DWORD DVar1;
  
  if (DAT_6fbe43f8 != (code *)0x0) {
    DVar1 = GetTickCount();
    if (100 < DVar1 - _DAT_6fbe43fc) {
      _DAT_6fbe43fc = DVar1;
      (*DAT_6fbe43f8)(0);
    }
  }
  return;
}

