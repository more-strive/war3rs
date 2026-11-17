
void FUN_6f056af0(uint param_1,undefined4 param_2,int param_3)

{
  int *piVar1;
  int iVar2;
  undefined4 *puVar3;
  bool bVar4;
  bool bVar5;
  char *pcVar6;
  undefined4 *puVar7;
  uint uVar8;
  undefined4 *puVar9;
  undefined4 *puVar10;
  int *piVar11;
  
  pcVar6 = (char *)FUN_6f0565e0(1);
  bVar5 = false;
  uVar8 = (byte)pcVar6[1] - 1 & param_1;
  puVar9 = *(undefined4 **)(*(int *)(pcVar6 + 4) + uVar8 * 4);
  piVar11 = (int *)(*(int *)(pcVar6 + 4) + uVar8 * 4);
  piVar1 = piVar11;
  if (puVar9 == (undefined4 *)0x0) {
    puVar7 = (undefined4 *)0x0;
  }
  else {
    puVar7 = (undefined4 *)*puVar9;
  }
joined_r0x6f056b47:
  do {
    if (puVar7 == (undefined4 *)0x0) {
LAB_6f056bd6:
      puVar7 = (undefined4 *)FUN_6f04d150(0,s___AUObserverEventReg___6fb7b5c0,0xfffffffe);
      if (puVar7 != (undefined4 *)0x0) {
        *puVar7 = 0;
        puVar7[2] = 0;
      }
      if ((undefined4 *)*piVar11 == (undefined4 *)0x0) {
        *puVar7 = puVar7;
      }
      else {
        *puVar7 = *(undefined4 *)*piVar11;
        *(undefined4 **)*piVar11 = puVar7;
      }
      bVar4 = false;
      *piVar11 = (int)puVar7;
      puVar7[1] = param_1;
LAB_6f056c25:
      puVar7[3] = param_2;
      if (param_3 != 0) {
        *(int *)(param_3 + 4) = *(int *)(param_3 + 4) + 1;
      }
      puVar9 = (undefined4 *)puVar7[2];
      if (puVar9 != (undefined4 *)0x0) {
        piVar11 = puVar9 + 1;
        *piVar11 = *piVar11 + -1;
        if (*piVar11 == 0) {
          (**(code **)*puVar9)();
        }
      }
      puVar7[2] = param_3;
      if ((!bVar4) && (!bVar5)) {
        FUN_6f0566b0();
      }
      return;
    }
    iVar2 = puVar7[2];
    if (iVar2 == 0) {
      if (*pcVar6 == '\0') {
        puVar10 = (undefined4 *)*puVar7;
        *puVar9 = puVar10;
        if (puVar7 == (undefined4 *)*piVar1) {
          if (puVar9 == (undefined4 *)*piVar1) {
            puVar9 = (undefined4 *)0x0;
          }
          *piVar1 = (int)puVar9;
          puVar10 = (undefined4 *)0x0;
        }
        *puVar7 = 0;
        puVar3 = (undefined4 *)puVar7[2];
        if (puVar3 != (undefined4 *)0x0) {
          piVar1 = puVar3 + 1;
          *piVar1 = *piVar1 + -1;
          if (*piVar1 == 0) {
            (**(code **)*puVar3)();
          }
        }
        FUN_6f04d1f0(puVar7,0,0);
        piVar1 = piVar11;
        puVar7 = puVar10;
        goto joined_r0x6f056b47;
      }
    }
    else if ((puVar7[1] == param_1) && (bVar5 = true, iVar2 == param_3)) {
      bVar4 = true;
      goto LAB_6f056c25;
    }
    if (puVar7 == (undefined4 *)*piVar1) goto LAB_6f056bd6;
    puVar9 = puVar7;
    puVar7 = (undefined4 *)*puVar7;
  } while( true );
}

