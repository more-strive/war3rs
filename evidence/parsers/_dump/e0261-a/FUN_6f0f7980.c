
undefined4
FUN_6f0f7980(int *param_1,int *param_2,undefined4 param_3,undefined4 param_4,code *param_5)

{
  int iVar1;
  int iVar2;
  
  iVar2 = param_1[2];
  iVar1 = param_1[1];
  param_2[1] = iVar2 + -2;
  *param_2 = iVar1;
  if (*param_1 <= iVar2 + -2) {
    do {
      iVar2 = FUN_6f0f5a10(param_2,param_3,param_4);
      if (iVar2 != 0) {
        if (param_5 == (code *)0x0) {
          return 1;
        }
        FUN_6f053b90();
        FUN_6f053b90();
        iVar2 = (*param_5)();
        if (iVar2 != 0) {
          return 1;
        }
      }
      param_2[1] = param_2[1] + -1;
    } while (*param_1 <= param_2[1]);
  }
  iVar2 = param_1[1];
  iVar1 = *param_1;
  *param_2 = iVar2 + 1;
  param_2[1] = iVar1;
  if (iVar2 + 1 < param_1[3]) {
    do {
      iVar2 = FUN_6f0f5a10(param_2,param_3,param_4);
      if (iVar2 != 0) {
        if (param_5 == (code *)0x0) {
          return 1;
        }
        FUN_6f053b90();
        FUN_6f053b90();
        iVar2 = (*param_5)();
        if (iVar2 != 0) {
          return 1;
        }
      }
      *param_2 = *param_2 + 1;
    } while (*param_2 < param_1[3]);
  }
  iVar2 = *param_1;
  iVar1 = param_1[3];
  param_2[1] = iVar2 + 1;
  *param_2 = iVar1 + -1;
  if (iVar2 + 1 < param_1[2]) {
    do {
      iVar2 = FUN_6f0f5a10(param_2,param_3,param_4);
      if (iVar2 != 0) {
        if (param_5 == (code *)0x0) {
          return 1;
        }
        FUN_6f053b90();
        FUN_6f053b90();
        iVar2 = (*param_5)();
        if (iVar2 != 0) {
          return 1;
        }
      }
      param_2[1] = param_2[1] + 1;
    } while (param_2[1] < param_1[2]);
  }
  iVar2 = param_1[3];
  param_2[1] = param_1[2] + -1;
  *param_2 = iVar2 + -2;
  if (param_1[1] <= iVar2 + -2) {
    do {
      iVar2 = FUN_6f0f5a10(param_2,param_3,param_4);
      if (iVar2 != 0) {
        if (param_5 == (code *)0x0) {
          return 1;
        }
        FUN_6f053b90();
        FUN_6f053b90();
        iVar2 = (*param_5)();
        if (iVar2 != 0) {
          return 1;
        }
      }
      *param_2 = *param_2 + -1;
    } while (param_1[1] <= *param_2);
  }
  return 0;
}

