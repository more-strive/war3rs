
void FUN_6f69bea0(void)

{
  int *piVar1;
  ushort uVar2;
  undefined4 *puVar3;
  uint uVar4;
  int iVar5;
  uint uVar6;
  int in_ECX;
  undefined1 *puVar7;
  undefined4 uVar8;
  undefined4 local_17c;
  undefined1 local_178 [4];
  undefined4 *local_174;
  undefined4 local_170;
  undefined4 local_16c;
  uint local_168;
  undefined1 local_164 [336];
  uint local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f92d821;
  local_10 = ExceptionList;
  uVar4 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  local_14 = uVar4;
  iVar5 = FUN_6f1c3330(*(undefined1 *)(in_ECX + 0x15));
  uVar8 = *(undefined4 *)(iVar5 + 0x34);
  local_174 = (undefined4 *)0x0;
  local_170 = 0;
  local_16c = 0;
  memset(local_164,0,0x150);
  local_168 = 0;
  local_8 = 1;
  iVar5 = FUN_6f037350(uVar4);
  if (iVar5 == 0) {
    if (local_174 == (undefined4 *)0x0) goto LAB_6f69bfa1;
    piVar1 = local_174 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*local_174)();
    }
  }
  else {
    if (*(int *)(iVar5 + 0xc) == 0x2b61676c) {
      FUN_6f0380b0(*(undefined4 *)(iVar5 + 0x54));
      goto LAB_6f69bfa1;
    }
    if (local_174 == (undefined4 *)0x0) goto LAB_6f69bfa1;
    piVar1 = local_174 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*local_174)();
      local_174 = (undefined4 *)0x0;
      goto LAB_6f69bfa1;
    }
  }
  local_174 = (undefined4 *)0x0;
LAB_6f69bfa1:
  local_17c = 1;
  local_170 = uVar8;
  FUN_6f272150(&LAB_6f69f580,&local_17c);
  puVar3 = local_174;
  local_16c = local_17c;
  uVar2 = *(ushort *)(in_ECX + 0x18);
  if (local_174 != (undefined4 *)0x0) {
    local_174[1] = local_174[1] + 1;
  }
  local_8 = CONCAT31(local_8._1_3_,2);
  if ((*(byte *)(in_ECX + 0x18) & 0x40) == 0) {
    FUN_6f272150(FUN_6f69c0d0,local_178);
  }
  else {
    FUN_6f272110(FUN_6f69c0d0,local_178);
  }
  FUN_6f78bfc0(0x1c,FUN_6f69f500);
  uVar4 = 0;
  if (local_168 != 0) {
    puVar7 = local_164;
    do {
      uVar8 = *(undefined4 *)(puVar7 + 0x18);
      uVar6 = (uint)*(ushort *)(in_ECX + 0x18);
      FUN_6f673200(puVar3);
      FUN_6f69bc60(uVar6,uVar8);
      if ((uVar2 >> 2 & 1) != 0) break;
      uVar4 = uVar4 + 1;
      puVar7 = puVar7 + 0x1c;
    } while (uVar4 < local_168);
  }
  local_8 = CONCAT31(local_8._1_3_,1);
  if (puVar3 != (undefined4 *)0x0) {
    piVar1 = puVar3 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*puVar3)();
    }
  }
  local_8 = 0xffffffff;
  if (local_174 != (undefined4 *)0x0) {
    piVar1 = local_174 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*local_174)();
    }
  }
  ExceptionList = local_10;
  FUN_6f771125();
  return;
}

