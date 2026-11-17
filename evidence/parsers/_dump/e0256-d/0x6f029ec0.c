
int FUN_6f029ec0(void)

{
  int iVar1;
  uint uVar2;
  
  if (DAT_6fb5930c == -1) {
    iVar1 = FUN_6f021fb0();
    if (((*(int *)(iVar1 + 4) == 0) && (*(int *)(iVar1 + 8) == 0)) ||
       (iVar1 = FUN_6f022250(&DAT_6f951b14,"FoodCeiling"), iVar1 == 0)) {
      uVar2 = 0;
      if (DAT_6fb592f0 < 2) {
        uVar2 = DAT_6fb592f0;
      }
      DAT_6fb5930c = (&DAT_6f951e90)[uVar2];
    }
    else {
      DAT_6fb5930c = FUN_6f022080(&DAT_6f951b14,"FoodCeiling",0);
      if (DAT_6fb5930c < 1) {
        DAT_6fb5930c = 1;
        return 1;
      }
      if (300 < DAT_6fb5930c) {
        DAT_6fb5930c = 300;
        return 300;
      }
    }
  }
  return DAT_6fb5930c;
}

