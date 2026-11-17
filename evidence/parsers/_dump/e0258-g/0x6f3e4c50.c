
void FUN_6f3e4c50(int param_1,int param_2)

{
  undefined4 uVar1;
  bool bVar2;
  int *piVar3;
  int iVar4;
  undefined4 uVar5;
  int in_ECX;
  int *piVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  undefined1 *puVar9;
  undefined4 uVar10;
  int local_8c;
  undefined1 local_88 [128];
  uint local_8;
  
  local_8 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  FUN_6f400650();
  piVar3 = *(int **)(in_ECX + 0x30);
  if (piVar3 == (int *)0x0) {
    piVar3 = (int *)FUN_6f038ae0();
  }
  if (param_2 == 0) {
    FUN_6f668890();
  }
  FUN_6f056e00(0x80261,in_ECX);
  uVar1 = *(undefined4 *)(in_ECX + 0x94);
  local_8c = 0;
  if (param_1 == 0) {
    iVar4 = FUN_6f6ad030();
    if (iVar4 == 0) {
      FUN_6f23e630(*(undefined4 *)(in_ECX + 0x94),0);
    }
    else {
      FUN_6f245300(*(undefined4 *)(in_ECX + 0x94),0);
    }
    FUN_6f090b00(0x80);
    uVar5 = FUN_6f326ba0(0x80);
    Ordinal_503(local_88,uVar5);
    FUN_6f668e40();
    puVar9 = local_88;
    uVar7 = 1;
    uVar5 = 0;
    FUN_6f3255d0(0,1,puVar9);
    FUN_6f35a010(uVar5,uVar7,puVar9);
    bVar2 = true;
  }
  else {
    FUN_6f23e630(uVar1,0);
    FUN_6f02a4b0("ResearchRefundRate",0);
    piVar6 = &local_8c;
    uVar10 = 0;
    uVar8 = 0;
    uVar7 = 0;
    FUN_6f6ac570(piVar6,0,0,0);
    FUN_6f053b90();
    FUN_6f0527e0(piVar6);
    uVar5 = FUN_6f052f30();
    FUN_6f23db10(uVar5,uVar7,uVar8,uVar10);
    piVar6 = &local_8c;
    uVar10 = 0;
    uVar8 = 0;
    uVar7 = 0;
    FUN_6f6ad240(piVar6,0,0,0);
    FUN_6f053b90();
    FUN_6f0527e0(piVar6);
    uVar5 = FUN_6f052f30();
    FUN_6f23db50(uVar5,uVar7,uVar8,uVar10);
    local_8c = 1;
    bVar2 = false;
  }
  FUN_6f358ba0();
  *(undefined4 *)(in_ECX + 0x94) = 0;
  *(undefined4 *)(in_ECX + 0x98) = 0;
  FUN_6f46f180(0,0,0,0);
  FUN_6f3e9fa0(0,1);
  FUN_6f46f270(0);
  iVar4 = FUN_6f46f440(0x416d6963,0,0,1,1);
  if (iVar4 != 0) {
    FUN_6f3e9fa0(0,1);
  }
  FUN_6f6776c0(0x25);
  (**(code **)(*piVar3 + 0x8c))(4,0,1);
  FUN_6f3e4860();
  if (bVar2) {
    FUN_6f65ef60(uVar1);
  }
  if (local_8c != 0) {
    FUN_6f65ee40(uVar1);
  }
  FUN_6f771125();
  return;
}

